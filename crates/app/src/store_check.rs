//! Background store check: lists faces for a watch, downloads a random
//! sample into a temp folder and cross-checks their format.
//!
//! Network and file I/O happen on a dedicated worker thread so the egui UI
//! never blocks. Parsing, URL building and format rules live in
//! `dawatchface_core::format_id`.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use dawatchface_core::format_id::{
    Consensus, SAMPLE_COUNT, SAMPLE_PAGES, SAMPLE_PER_PAGE, SampleObservation, StoreFace,
    StoreParams, cross_check, detect_format, face_list_url, parse_face_list, parse_resolve,
    resolve_url, sample_file_name, shuffled_indices,
};
use eframe::egui;
use uuid::Uuid;

/// Hard cap for a single downloaded pack (the watch limit is 1.5 MB).
pub const MAX_DOWNLOAD_BYTES: u64 = 16 * 1024 * 1024;
/// Hard cap for JSON responses from the store.
const MAX_JSON_BYTES: u64 = 2 * 1024 * 1024;
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_ATTEMPTS: u32 = 2;
const RETRY_DELAY: Duration = Duration::from_millis(400);

/// A request to check the store format for one watch.
#[derive(Clone, Debug)]
pub struct CheckRequest {
    pub generation: u64,
    pub params: StoreParams,
}

/// A face that could not be resolved, downloaded or saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleFailure {
    pub id: i64,
    pub name: String,
    pub error: String,
}

/// Final result of one check run.
#[derive(Clone, Debug)]
pub enum CheckOutcome {
    /// The store could not be queried at all (network, bad response, no faces).
    Failed { error: String },
    /// The store was queried; individual face failures are listed separately.
    Finished {
        folder: PathBuf,
        pool_size: usize,
        samples: Vec<SampleObservation>,
        failures: Vec<SampleFailure>,
        consensus: Consensus,
    },
}

/// Messages sent from the worker thread back to the UI.
#[derive(Clone, Debug)]
pub enum CheckEvent {
    Progress {
        generation: u64,
        message: String,
    },
    Done {
        generation: u64,
        outcome: CheckOutcome,
    },
}

/// Dedicated thread that runs store checks one at a time.
pub struct StoreCheckWorker {
    tx: Sender<CheckRequest>,
    rx: Receiver<CheckEvent>,
}

impl StoreCheckWorker {
    pub fn spawn(ctx: egui::Context) -> Self {
        let (req_tx, req_rx) = channel::<CheckRequest>();
        let (ev_tx, ev_rx) = channel::<CheckEvent>();
        let _ = thread::Builder::new()
            .name("dawatchface-store-check".to_string())
            .spawn(move || {
                while let Ok(req) = req_rx.recv() {
                    let generation = req.generation;
                    let mut report = |message: String| {
                        let _ = ev_tx.send(CheckEvent::Progress {
                            generation,
                            message,
                        });
                        ctx.request_repaint();
                    };
                    let outcome = run_check(&req.params, &mut report);
                    let _ = ev_tx.send(CheckEvent::Done {
                        generation,
                        outcome,
                    });
                    ctx.request_repaint();
                }
            })
            .expect("failed to spawn store check worker");
        Self {
            tx: req_tx,
            rx: ev_rx,
        }
    }

    pub fn submit(&self, req: CheckRequest) {
        let _ = self.tx.send(req);
    }

    pub fn try_recv(&self) -> Option<CheckEvent> {
        self.rx.try_recv().ok()
    }
}

#[cfg(windows)]
fn tls_config() -> ureq::tls::TlsConfig {
    ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .build()
}

#[cfg(not(windows))]
fn tls_config() -> ureq::tls::TlsConfig {
    ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .build()
}

fn build_agent() -> ureq::Agent {
    let tls = tls_config();
    let config = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(HTTP_TIMEOUT))
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .user_agent(concat!("daWatchFace/", env!("CARGO_PKG_VERSION")))
        .build();
    config.into()
}

fn describe_error(err: ureq::Error) -> String {
    match err {
        ureq::Error::StatusCode(code) => format!("store returned HTTP {code}"),
        ureq::Error::Timeout(_) => "request timed out".to_string(),
        ureq::Error::HostNotFound => "server not found (DNS lookup failed)".to_string(),
        ureq::Error::ConnectionFailed => "could not connect to the server".to_string(),
        ureq::Error::Io(e) => format!("network error: {e}"),
        ureq::Error::BodyExceedsLimit(limit) => {
            format!("response is larger than the {limit}-byte limit")
        }
        other => format!("{other}"),
    }
}

/// GET a JSON document as text, retrying transient failures once.
fn get_text(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let mut last_error = String::new();
    for attempt in 1..=MAX_ATTEMPTS {
        let result = agent
            .get(url)
            .header("Accept", "application/json")
            .call()
            .and_then(|mut resp| {
                resp.body_mut()
                    .with_config()
                    .limit(MAX_JSON_BYTES)
                    .read_to_string()
            });
        match result {
            Ok(text) => return Ok(text),
            Err(err) => last_error = describe_error(err),
        }
        if attempt < MAX_ATTEMPTS {
            thread::sleep(RETRY_DELAY);
        }
    }
    Err(last_error)
}

/// GET a face pack as bytes, retrying transient failures once.
fn get_bytes(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let mut last_error = String::new();
    for attempt in 1..=MAX_ATTEMPTS {
        let result = agent.get(url).call().and_then(|mut resp| {
            if let Some(len) = resp.body().content_length()
                && len > limit
            {
                return Err(ureq::Error::BodyExceedsLimit(limit));
            }
            resp.body_mut().with_config().limit(limit).read_to_vec()
        });
        match result {
            Ok(bytes) => return Ok(bytes),
            Err(err) => last_error = describe_error(err),
        }
        if attempt < MAX_ATTEMPTS {
            thread::sleep(RETRY_DELAY);
        }
    }
    Err(last_error)
}

/// Create the per-run temp folder under `<system temp>/daWatchFace`.
fn create_run_dir() -> Result<PathBuf, String> {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let id = Uuid::new_v4().simple().to_string();
    let dir = std::env::temp_dir()
        .join("daWatchFace")
        .join(format!("watch-format-{stamp}-{}", &id[..6]));
    fs::create_dir_all(&dir)
        .map_err(|e| format!("could not create temp folder {}: {e}", dir.display()))?;
    Ok(dir)
}

fn display_name(id: i64, name: &str) -> String {
    if name.trim().is_empty() {
        format!("face #{id}")
    } else {
        format!("{} (#{id})", name.trim())
    }
}

/// Run one full check: list faces, pick random samples, resolve + download
/// each into a fresh temp folder, then cross-check the results.
fn run_check(params: &StoreParams, progress: &mut dyn FnMut(String)) -> CheckOutcome {
    let agent = build_agent();

    // 1. Collect the face pool across the first few pages.
    let mut pool: Vec<StoreFace> = Vec::new();
    let mut seen: HashSet<i64> = HashSet::new();
    for page in 1..=SAMPLE_PAGES {
        progress(format!("Listing store faces (page {page})…"));
        let url = face_list_url(params, page, SAMPLE_PER_PAGE);
        let text = match get_text(&agent, &url) {
            Ok(text) => text,
            Err(err) => {
                if pool.is_empty() {
                    return CheckOutcome::Failed {
                        error: format!("Could not load the face list from the store: {err}"),
                    };
                }
                break;
            }
        };
        let faces = match parse_face_list(&text) {
            Ok(faces) => faces,
            Err(err) => {
                if pool.is_empty() {
                    return CheckOutcome::Failed {
                        error: format!("Could not read the face list: {err}"),
                    };
                }
                break;
            }
        };
        let page_len = faces.len();
        for face in faces {
            if seen.insert(face.id) {
                pool.push(face);
            }
        }
        if page_len < SAMPLE_PER_PAGE as usize {
            break;
        }
    }
    if pool.is_empty() {
        return CheckOutcome::Failed {
            error: "The store returned no watch faces for these values. Check the tpls, fv, api_ver, func_ver and max_size copied from daWatch.".to_string(),
        };
    }

    let folder = match create_run_dir() {
        Ok(folder) => folder,
        Err(error) => return CheckOutcome::Failed { error },
    };

    // 2. Pick a random sample of distinct faces.
    let seed = Uuid::new_v4().as_u128() as u64;
    let order = shuffled_indices(pool.len(), seed);
    let wanted = SAMPLE_COUNT.min(pool.len());
    let mut samples: Vec<SampleObservation> = Vec::new();
    let mut failures: Vec<SampleFailure> = Vec::new();

    for (index, &pool_index) in order.iter().take(wanted).enumerate() {
        let face = &pool[pool_index];
        let label = display_name(face.id, &face.name);
        progress(format!(
            "Downloading face {} of {wanted}: {label}…",
            index + 1
        ));

        let resolve_result =
            get_text(&agent, &resolve_url(face.id)).and_then(|text| parse_resolve(&text));
        let resolved = match resolve_result {
            Ok(resolved) => resolved,
            Err(error) => {
                failures.push(SampleFailure {
                    id: face.id,
                    name: face.name.clone(),
                    error: format!("could not resolve face: {error}"),
                });
                continue;
            }
        };

        let bytes = match get_bytes(&agent, &resolved.file, MAX_DOWNLOAD_BYTES) {
            Ok(bytes) => bytes,
            Err(error) => {
                failures.push(SampleFailure {
                    id: face.id,
                    name: face.name.clone(),
                    error: format!("could not download face: {error}"),
                });
                continue;
            }
        };

        let detected = detect_format(&bytes);
        let file_name = sample_file_name(face.id, &face.name);
        if let Err(e) = fs::write(folder.join(&file_name), &bytes) {
            failures.push(SampleFailure {
                id: face.id,
                name: face.name.clone(),
                error: format!("could not save {file_name}: {e}"),
            });
            continue;
        }
        samples.push(SampleObservation {
            id: face.id,
            name: face.name.clone(),
            listed_size: face.size,
            actual_size: bytes.len() as u64,
            file_name,
            detected,
        });
    }

    let consensus = cross_check(&samples);
    CheckOutcome::Finished {
        folder,
        pool_size: pool.len(),
        samples,
        failures,
        consensus,
    }
}

/// Format a byte count for compact display, e.g. `236,880 B` or `1.5 MB`.
pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_byte_counts() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(1_572_864), "1.50 MB");
    }

    #[test]
    fn creates_unique_run_folders() {
        let a = create_run_dir().unwrap();
        let b = create_run_dir().unwrap();
        assert_ne!(a, b);
        assert!(a.is_dir());
        assert!(b.is_dir());
        assert!(a.starts_with(std::env::temp_dir().join("daWatchFace")));
        let _ = fs::remove_dir_all(&a);
        let _ = fs::remove_dir_all(&b);
    }

    #[test]
    #[ignore = "hits the live MoYoung store; needs DAWATCHFACE_LIVE_{TPLS,FV,API_VER,FUNC_VER,MAX_SIZE}"]
    fn live_check_sample_watch() {
        // The app ships no watch values; the live test reads them from the
        // environment (same values the user enters in the Watch format tab).
        let var = |key: &str| std::env::var(format!("DAWATCHFACE_LIVE_{key}")).unwrap_or_default();
        let params = StoreParams {
            tpls: var("TPLS"),
            fv: var("FV"),
            api_ver: var("API_VER"),
            func_ver: var("FUNC_VER"),
            max_size: var("MAX_SIZE"),
        };
        assert!(params.validate().is_ok());
        let mut messages = Vec::new();
        let outcome = run_check(&params, &mut |m| messages.push(m));
        match outcome {
            CheckOutcome::Failed { error } => panic!("live check failed: {error}"),
            CheckOutcome::Finished {
                folder,
                pool_size,
                samples,
                failures,
                consensus,
            } => {
                assert!(pool_size > 0);
                assert!(!messages.is_empty());
                assert!(failures.is_empty(), "failures: {failures:?}");
                assert_eq!(samples.len(), SAMPLE_COUNT);
                for sample in &samples {
                    assert!(folder.join(&sample.file_name).is_file());
                }
                assert!(matches!(
                    consensus,
                    Consensus::Agree {
                        supported: true,
                        ..
                    }
                ));
                let _ = fs::remove_dir_all(&folder);
            }
        }
    }
}
