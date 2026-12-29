//! MoYoung watch-face store helpers and format identification.
//!
//! The desktop "Watch format" tab uses these pure helpers to build requests
//! from the values shown in daWatch's About screen, parse store responses,
//! inspect downloaded packs and cross-check several samples. Nothing here
//! performs network or file I/O, so the rules can be tested headlessly.

use std::collections::HashSet;

use serde_json::Value;

use crate::CANVAS_H;
use crate::CANVAS_W;

/// Base URL of the MoYoung store API used by the new (`/faces/new`) store.
pub const STORE_BASE: &str = "https://api-cdn.moyoung.com";
/// The store language sent with list requests.
pub const STORE_LANG: &str = "en";

/// Number of random faces downloaded for one identification run.
pub const SAMPLE_COUNT: usize = 5;
/// Maximum `face-list` pages scanned to build the random sample pool.
pub const SAMPLE_PAGES: u32 = 5;
/// `per_page` value used for `face-list`.
pub const SAMPLE_PER_PAGE: u32 = 20;

/// Canvas size produced by daWatchFace.
pub const SUPPORTED_CANVAS: CanvasSize = CanvasSize {
    width: CANVAS_W as u16,
    height: CANVAS_H as u16,
};

/// Watch-specific values required by the MoYoung store API.
///
/// There are no built-in defaults: every value is entered by the user from
/// the values shown in the daWatch app, so `Default` leaves all fields empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreParams {
    pub tpls: String,
    pub fv: String,
    pub api_ver: String,
    pub func_ver: String,
    pub max_size: String,
}

impl StoreParams {
    /// Validate the user-entered values, returning a message for the first
    /// problem found.
    pub fn validate(&self) -> Result<(), String> {
        let tpls = self.tpls.trim();
        if tpls.is_empty() {
            return Err("Enter the watch's face templates (tpls) from daWatch.".to_string());
        }
        if !tpls.split(',').all(|part| {
            let p = part.trim();
            !p.is_empty() && p.len() <= 10 && p.bytes().all(|b| b.is_ascii_digit())
        }) {
            return Err(
                "Face templates (tpls) must be whole numbers separated by commas.".to_string(),
            );
        }

        let fv = self.fv.trim();
        if fv.is_empty() {
            return Err("Enter the firmware version (fv) from daWatch.".to_string());
        }
        if fv.len() > 64
            || !fv
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+'))
        {
            return Err(
                "Firmware version (fv) may only contain letters, digits and . _ - +.".to_string(),
            );
        }

        let api_ver = self.api_ver.trim();
        if api_ver.is_empty() || !api_ver.bytes().all(|b| b.is_ascii_digit()) {
            return Err("Store API version (api_ver) must be a whole number.".to_string());
        }
        if api_ver.parse::<u32>().is_err() {
            return Err("Store API version (api_ver) is too large.".to_string());
        }

        let func_ver = self.func_ver.trim();
        if func_ver.is_empty() || !func_ver.bytes().all(|b| b.is_ascii_digit()) {
            return Err("Feature version (func_ver) must be a whole number.".to_string());
        }
        if func_ver.parse::<u32>().is_err() {
            return Err("Feature version (func_ver) is too large.".to_string());
        }

        let max_size = self.max_size.trim();
        if max_size.is_empty() || !max_size.bytes().all(|b| b.is_ascii_digit()) {
            return Err("Max face size (max_size) must be a whole number of bytes.".to_string());
        }
        match max_size.parse::<u64>() {
            Ok(n) if (1..=512 * 1024 * 1024).contains(&n) => {}
            Ok(_) => {
                return Err(
                    "Max face size (max_size) must be between 1 byte and 512 MB.".to_string(),
                );
            }
            Err(_) => {
                return Err("Max face size (max_size) is too large.".to_string());
            }
        }
        Ok(())
    }

    /// `tpls` with surrounding whitespace removed from each comma-separated id.
    pub fn tpls_value(&self) -> String {
        self.tpls
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// Percent-encode one query-string value (RFC 3986 unreserved bytes pass
/// through unchanged).
pub fn encode_query_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `/faces/new/face-list` URL for one page.
pub fn face_list_url(params: &StoreParams, page: u32, per_page: u32) -> String {
    format!(
        "{STORE_BASE}/faces/new/face-list?lang={}&tpls={}&fv={}&max_size={}&p={page}&per_page={per_page}&api_ver={}&func_ver={}",
        encode_query_value(STORE_LANG),
        encode_query_value(&params.tpls_value()),
        encode_query_value(params.fv.trim()),
        encode_query_value(params.max_size.trim()),
        encode_query_value(params.api_ver.trim()),
        encode_query_value(params.func_ver.trim()),
    )
}

/// `/faces/new/{id}` URL that resolves a face to its direct file URL.
pub fn resolve_url(id: i64) -> String {
    format!("{STORE_BASE}/faces/new/{id}")
}

/// One face entry returned by `face-list`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreFace {
    pub id: i64,
    pub name: String,
    pub size: Option<u64>,
    pub preview: Option<String>,
}

/// Parse a `face-list` response. The documented shape is
/// `{"code":0,"data":[...],"total":N}`; a `{faces:[...]}` object is tolerated
/// as well, matching `scripts/fetch_faces.py`.
pub fn parse_face_list(json: &str) -> Result<Vec<StoreFace>, String> {
    let root: Value =
        serde_json::from_str(json).map_err(|e| format!("store returned invalid JSON: {e}"))?;
    check_store_code(&root)?;
    let items = match root.get("data") {
        Some(Value::Array(items)) => Some(items.as_slice()),
        Some(Value::Object(obj)) => obj
            .get("faces")
            .and_then(Value::as_array)
            .map(Vec::as_slice),
        _ => None,
    };
    let mut faces = Vec::new();
    let mut seen = HashSet::new();
    for item in items.into_iter().flatten() {
        let Some(face) = parse_face_entry(item) else {
            continue;
        };
        if seen.insert(face.id) {
            faces.push(face);
        }
    }
    Ok(faces)
}

fn parse_face_entry(value: &Value) -> Option<StoreFace> {
    let obj = value.as_object()?;
    let id = match obj.get("id") {
        Some(Value::Number(n)) => n.as_i64()?,
        Some(Value::String(s)) => s.trim().parse::<i64>().ok()?,
        _ => return None,
    };
    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let size = obj.get("size").and_then(Value::as_u64).filter(|&n| n > 0);
    let preview = obj
        .get("preview")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(StoreFace {
        id,
        name,
        size,
        preview,
    })
}

/// A successful `/faces/new/{id}` resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedFace {
    pub file: String,
    pub preview: Option<String>,
}

/// Parse `/faces/new/{id}`: `{code, file, preview, message}`.
pub fn parse_resolve(json: &str) -> Result<ResolvedFace, String> {
    let root: Value =
        serde_json::from_str(json).map_err(|e| format!("store returned invalid JSON: {e}"))?;
    check_store_code(&root)?;
    let file = root
        .get("file")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if file.is_empty() {
        return Err("store returned no download URL".to_string());
    }
    if !(file.starts_with("https://") || file.starts_with("http://")) {
        return Err("store returned an unsupported download URL".to_string());
    }
    let preview = root
        .get("preview")
        .and_then(Value::as_str)
        .map(str::to_string);
    Ok(ResolvedFace { file, preview })
}

fn check_store_code(root: &Value) -> Result<(), String> {
    let code = root.get("code").and_then(Value::as_i64).unwrap_or(0);
    if code == 0 {
        return Ok(());
    }
    let message = root
        .get("message")
        .and_then(Value::as_str)
        .filter(|m| !m.trim().is_empty())
        .unwrap_or("unknown error");
    Err(format!("store returned code {code}: {message}"))
}

/// Logical format family detected from the first bytes of a pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceFormat {
    /// `23 00 FF FF` — JieLi/CRP `0x23` v0, the "v2 New Format".
    JieLiV0,
    /// `23 01 FF FF` — `0x23` family for other screens.
    JieLiV1,
    /// Any other `23 xx` version byte.
    JieLiOther(u8),
    /// dawft Type A (`04`).
    DawftA,
    /// dawft Type B (`84`).
    DawftB,
    /// dawft Type C (`81`).
    DawftC,
    Unknown,
}

impl FaceFormat {
    pub fn label(self) -> String {
        match self {
            FaceFormat::JieLiV0 => "v2 New Format (0x23 v0)".to_string(),
            FaceFormat::JieLiV1 => "JieLi 0x23 v1 (other screens)".to_string(),
            FaceFormat::JieLiOther(v) => format!("JieLi 0x23 v{v} (unknown version)"),
            FaceFormat::DawftA => "dawft Type A (0x04)".to_string(),
            FaceFormat::DawftB => "dawft Type B (0x84)".to_string(),
            FaceFormat::DawftC => "dawft Type C (0x81)".to_string(),
            FaceFormat::Unknown => "Unknown format".to_string(),
        }
    }
}

/// Canvas dimensions stored in the `0x23` container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CanvasSize {
    pub width: u16,
    pub height: u16,
}

impl CanvasSize {
    pub fn label(self) -> String {
        format!("{} × {}", self.width, self.height)
    }
}

/// Result of inspecting one downloaded pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedFormat {
    /// First (up to) four bytes of the file.
    pub magic: Vec<u8>,
    pub file_len: usize,
    pub format: FaceFormat,
    pub canvas: Option<CanvasSize>,
    /// Problems with the header/container that make the sample malformed.
    pub anomalies: Vec<String>,
}

impl DetectedFormat {
    /// Uppercase hex of the leading bytes, e.g. `23 00 FF FF`.
    pub fn magic_hex(&self) -> String {
        self.magic
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// True only for a well-formed `0x23` v0 pack at 240 × 296.
    pub fn is_supported(&self) -> bool {
        self.format == FaceFormat::JieLiV0
            && self.canvas == Some(SUPPORTED_CANVAS)
            && self.anomalies.is_empty()
    }

    /// Explanation shown when the sample is not supported by daWatchFace.
    pub fn unsupported_reason(&self) -> Option<String> {
        if self.is_supported() {
            return None;
        }
        // For formats daWatchFace never builds, the format itself is the
        // reason; header quirks are only relevant when the format would
        // otherwise look supported.
        if self.format != FaceFormat::JieLiV0 && self.format != FaceFormat::Unknown {
            return Some(self.format_reason());
        }
        if !self.anomalies.is_empty() {
            return Some(self.anomalies.join("; "));
        }
        Some(self.format_reason())
    }

    fn format_reason(&self) -> String {
        let canvas_suffix = self
            .canvas
            .map(|c| format!(" at {}", c.label()))
            .unwrap_or_default();
        match self.format {
            FaceFormat::JieLiV0 => match self.canvas {
                Some(c) => format!(
                    "0x23 v0 pack at {}, but daWatchFace builds {} only",
                    c.label(),
                    SUPPORTED_CANVAS.label()
                ),
                None => "0x23 v0 pack whose canvas size could not be read".to_string(),
            },
            FaceFormat::JieLiV1 => {
                format!("0x23 v1 pack{canvas_suffix} — daWatchFace builds v0 only")
            }
            FaceFormat::JieLiOther(v) => {
                format!("0x23 version {v}{canvas_suffix} is not supported by daWatchFace")
            }
            FaceFormat::DawftA => {
                "dawft Type A (0x04) packs are not supported by daWatchFace".to_string()
            }
            FaceFormat::DawftB => {
                "dawft Type B (0x84) packs are not supported by daWatchFace".to_string()
            }
            FaceFormat::DawftC => {
                "dawft Type C (0x81) packs are not supported by daWatchFace".to_string()
            }
            FaceFormat::Unknown => format!(
                "magic {} is not a known watch-face format",
                self.magic_hex()
            ),
        }
    }
}

/// Sniff the format of a downloaded pack from its header and container.
pub fn detect_format(bytes: &[u8]) -> DetectedFormat {
    let magic: Vec<u8> = bytes.iter().take(4).copied().collect();
    let mut anomalies = Vec::new();
    let mut canvas = None;

    if bytes.len() < 4 {
        anomalies.push(format!("file is only {} byte(s)", bytes.len()));
        return DetectedFormat {
            magic,
            file_len: bytes.len(),
            format: FaceFormat::Unknown,
            canvas,
            anomalies,
        };
    }

    let format = if bytes[0] == 0x23 {
        let version = bytes[1];
        let format = match version {
            0 => FaceFormat::JieLiV0,
            1 => FaceFormat::JieLiV1,
            v => FaceFormat::JieLiOther(v),
        };
        if bytes[2] != 0xFF || bytes[3] != 0xFF {
            anomalies.push(format!(
                "header bytes 2-3 are {:02X} {:02X} (expected FF FF)",
                bytes[2], bytes[3]
            ));
        }
        if bytes.len() < 16 {
            anomalies.push("file is too short for the 0x23 header (needs 16 bytes)".to_string());
        } else {
            let container_off = u16::from_le_bytes([bytes[14], bytes[15]]) as usize;
            if container_off
                .checked_add(24)
                .is_some_and(|end| end <= bytes.len())
            {
                let width =
                    u16::from_le_bytes([bytes[container_off + 20], bytes[container_off + 21]]);
                let height =
                    u16::from_le_bytes([bytes[container_off + 22], bytes[container_off + 23]]);
                if (1..=4096).contains(&width) && (1..=4096).contains(&height) {
                    canvas = Some(CanvasSize { width, height });
                } else {
                    anomalies.push(format!(
                        "canvas size at container +20 is {width} × {height}"
                    ));
                }
                if format == FaceFormat::JieLiV0 {
                    let sig = [bytes[container_off], bytes[container_off + 1]];
                    if sig != [0x01, 0x23] {
                        anomalies.push(format!(
                            "container signature is {:02X} {:02X} (expected 01 23)",
                            sig[0], sig[1]
                        ));
                    }
                }
            } else if format == FaceFormat::JieLiV0 {
                anomalies.push(format!(
                    "container offset {container_off} is outside the file ({} bytes)",
                    bytes.len()
                ));
            }
        }
        format
    } else {
        match bytes[0] {
            0x04 => FaceFormat::DawftA,
            0x84 => FaceFormat::DawftB,
            0x81 => FaceFormat::DawftC,
            _ => FaceFormat::Unknown,
        }
    };

    DetectedFormat {
        magic,
        file_len: bytes.len(),
        format,
        canvas,
        anomalies,
    }
}

/// One downloaded sample plus the store's listed metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleObservation {
    pub id: i64,
    pub name: String,
    /// `size` from `face-list` when the store provided one.
    pub listed_size: Option<u64>,
    pub actual_size: u64,
    pub file_name: String,
    pub detected: DetectedFormat,
}

impl SampleObservation {
    /// `Some(true/false)` when the list gave a size to compare against.
    pub fn size_matches(&self) -> Option<bool> {
        self.listed_size.map(|listed| listed == self.actual_size)
    }
}

/// One distinct `(format, canvas)` group found across the samples.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatGroup {
    pub format: FaceFormat,
    pub canvas: Option<CanvasSize>,
    pub count: usize,
}

impl FormatGroup {
    pub fn describe(&self) -> String {
        let noun = if self.count == 1 { "sample" } else { "samples" };
        match self.canvas {
            Some(c) => format!(
                "{} {noun}: {} at {}",
                self.count,
                self.format.label(),
                c.label()
            ),
            None => format!("{} {noun}: {}", self.count, self.format.label()),
        }
    }
}

/// Cross-check outcome across all downloaded samples.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Consensus {
    Empty,
    /// Every sample has the same format and canvas.
    Agree {
        format: FaceFormat,
        canvas: Option<CanvasSize>,
        supported: bool,
        reason: Option<String>,
        size_mismatches: usize,
    },
    /// Samples differ in format or canvas.
    Disagree {
        groups: Vec<FormatGroup>,
        size_mismatches: usize,
    },
}

/// Cross-check downloaded samples: all must agree on format and canvas, and
/// every sample must be supported for the agreed result to be supported.
pub fn cross_check(samples: &[SampleObservation]) -> Consensus {
    if samples.is_empty() {
        return Consensus::Empty;
    }
    let size_mismatches = samples
        .iter()
        .filter(|s| s.size_matches() == Some(false))
        .count();
    let key = |s: &SampleObservation| (s.detected.format, s.detected.canvas);
    let first = key(&samples[0]);
    if samples.iter().all(|s| key(s) == first) {
        let supported = samples.iter().all(|s| s.detected.is_supported());
        let reason = if supported {
            None
        } else {
            samples.iter().find_map(|s| s.detected.unsupported_reason())
        };
        Consensus::Agree {
            format: first.0,
            canvas: first.1,
            supported,
            reason,
            size_mismatches,
        }
    } else {
        let mut groups: Vec<FormatGroup> = Vec::new();
        for sample in samples {
            let (format, canvas) = key(sample);
            if let Some(group) = groups
                .iter_mut()
                .find(|g| g.format == format && g.canvas == canvas)
            {
                group.count += 1;
            } else {
                groups.push(FormatGroup {
                    format,
                    canvas,
                    count: 1,
                });
            }
        }
        Consensus::Disagree {
            groups,
            size_mismatches,
        }
    }
}

/// File name used inside the temp folder, e.g. `31968_light_track.bin`.
pub fn sample_file_name(id: i64, name: &str) -> String {
    let mut slug = String::new();
    let mut last_sep = false;
    for ch in name.chars() {
        if slug.len() >= 40 {
            break;
        }
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
            slug.push(ch);
            last_sep = false;
        } else if !last_sep {
            slug.push('_');
            last_sep = true;
        }
    }
    let slug = slug.trim_matches('_');
    if slug.is_empty() {
        format!("{id}.bin")
    } else {
        format!("{id}_{slug}.bin")
    }
}

/// Deterministic Fisher–Yates shuffle used to pick random samples.
pub fn shuffled_indices(len: usize, seed: u64) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..len).collect();
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    for i in (1..len).rev() {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let random = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let j = (random as usize) % (i + 1);
        indices.swap(i, j);
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack_23(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = vec![0u8; 300];
        bytes[0..4].copy_from_slice(&[0x23, 0x00, 0xFF, 0xFF]);
        let container = 120usize;
        bytes[14..16].copy_from_slice(&(container as u16).to_le_bytes());
        bytes[container..container + 2].copy_from_slice(&[0x01, 0x23]);
        bytes[container + 20..container + 22].copy_from_slice(&width.to_le_bytes());
        bytes[container + 22..container + 24].copy_from_slice(&height.to_le_bytes());
        bytes
    }

    fn observation(id: i64, bytes: &[u8], listed: Option<u64>) -> SampleObservation {
        SampleObservation {
            id,
            name: format!("Face {id}"),
            listed_size: listed,
            actual_size: bytes.len() as u64,
            file_name: sample_file_name(id, &format!("Face {id}")),
            detected: detect_format(bytes),
        }
    }

    fn sample_params() -> StoreParams {
        StoreParams {
            tpls: "12".to_string(),
            fv: "TEST-1.2.3".to_string(),
            api_ver: "7".to_string(),
            func_ver: "1".to_string(),
            max_size: "1048576".to_string(),
        }
    }

    #[test]
    fn validates_store_params_and_builds_urls() {
        assert!(StoreParams::default().validate().is_err());
        let params = sample_params();
        assert!(params.validate().is_ok());
        let url = face_list_url(&params, 1, 20);
        assert_eq!(
            url,
            "https://api-cdn.moyoung.com/faces/new/face-list?lang=en&tpls=12&fv=TEST-1.2.3&max_size=1048576&p=1&per_page=20&api_ver=7&func_ver=1"
        );
        assert_eq!(
            resolve_url(31968),
            "https://api-cdn.moyoung.com/faces/new/31968"
        );
        assert_eq!(encode_query_value("a b&c"), "a%20b%26c");

        let spaced = StoreParams {
            tpls: " 12 , 34 ".to_string(),
            ..sample_params()
        };
        assert!(spaced.validate().is_ok());
        assert_eq!(spaced.tpls_value(), "12,34");
        assert!(face_list_url(&spaced, 2, 100).contains("tpls=12%2C34"));

        for bad in [
            StoreParams {
                tpls: "".to_string(),
                ..sample_params()
            },
            StoreParams {
                tpls: "12,,".to_string(),
                ..sample_params()
            },
            StoreParams {
                fv: "bad fv".to_string(),
                ..sample_params()
            },
            StoreParams {
                api_ver: "x".to_string(),
                ..sample_params()
            },
            StoreParams {
                func_ver: "-1".to_string(),
                ..sample_params()
            },
            StoreParams {
                max_size: "0".to_string(),
                ..sample_params()
            },
        ] {
            assert!(bad.validate().is_err());
        }
    }

    #[test]
    fn parses_face_list_and_resolve_responses() {
        let list = r#"{"code":0,"data":[
            {"id":34430,"name":" Noel Whisper ","size":236880,"preview":"https://x/p.png"},
            {"id":34430,"name":"duplicate","size":1},
            {"id":"33150","name":null,"size":0},
            {"name":"missing id"}
        ],"message":"ok","total":2}"#;
        let faces = parse_face_list(list).unwrap();
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[0].id, 34430);
        assert_eq!(faces[0].name, "Noel Whisper");
        assert_eq!(faces[0].size, Some(236880));
        assert_eq!(faces[1].id, 33150);
        assert_eq!(faces[1].name, "");
        assert_eq!(faces[1].size, None);

        let wrapped = r#"{"code":0,"data":{"faces":[{"id":1,"name":"A","size":10}]}}"#;
        assert_eq!(parse_face_list(wrapped).unwrap()[0].id, 1);

        let err = parse_face_list(r#"{"code":-2,"message":"not found","data":[]}"#).unwrap_err();
        assert!(err.contains("code -2"));
        assert!(parse_face_list("not json").is_err());
        assert!(
            parse_face_list(r#"{"code":0,"data":[]}"#)
                .unwrap()
                .is_empty()
        );

        let resolved = parse_resolve(
            r#"{"code":0,"file":"https://cdn.example/file.bin","preview":"https://cdn.example/p.png","message":"ok"}"#,
        )
        .unwrap();
        assert_eq!(resolved.file, "https://cdn.example/file.bin");
        assert_eq!(
            resolved.preview.as_deref(),
            Some("https://cdn.example/p.png")
        );
        assert!(parse_resolve(r#"{"code":0,"file":""}"#).is_err());
        assert!(parse_resolve(r#"{"code":-2,"message":"not found"}"#).is_err());
        assert!(parse_resolve(r#"{"code":0,"file":"ftp://x"}"#).is_err());
    }

    #[test]
    fn detects_supported_jieli_pack() {
        let detected = detect_format(&pack_23(240, 296));
        assert_eq!(detected.format, FaceFormat::JieLiV0);
        assert_eq!(detected.magic_hex(), "23 00 FF FF");
        assert_eq!(
            detected.canvas,
            Some(CanvasSize {
                width: 240,
                height: 296
            })
        );
        assert!(detected.anomalies.is_empty());
        assert!(detected.is_supported());
        assert_eq!(detected.unsupported_reason(), None);
        assert_eq!(detected.format.label(), "v2 New Format (0x23 v0)");
    }

    #[test]
    fn flags_unsupported_formats_and_anomalies() {
        let other_size = detect_format(&pack_23(240, 284));
        assert_eq!(other_size.format, FaceFormat::JieLiV0);
        assert!(!other_size.is_supported());
        assert!(
            other_size
                .unsupported_reason()
                .unwrap()
                .contains("240 × 284")
        );

        let mut v1 = pack_23(360, 360);
        v1[1] = 0x01;
        let detected = detect_format(&v1);
        assert_eq!(detected.format, FaceFormat::JieLiV1);
        assert_eq!(detected.canvas.unwrap().width, 360);
        assert!(!detected.is_supported());
        assert!(detected.unsupported_reason().unwrap().contains("v1"));

        let mut bad_header = pack_23(240, 296);
        bad_header[2] = 0x00;
        let detected = detect_format(&bad_header);
        assert!(!detected.is_supported());
        assert!(detected.unsupported_reason().unwrap().contains("FF FF"));

        for (first, format, label) in [
            (0x04u8, FaceFormat::DawftA, "dawft Type A (0x04)"),
            (0x84u8, FaceFormat::DawftB, "dawft Type B (0x84)"),
            (0x81u8, FaceFormat::DawftC, "dawft Type C (0x81)"),
            (0x55u8, FaceFormat::Unknown, "Unknown format"),
        ] {
            let mut bytes = vec![0u8; 64];
            bytes[0] = first;
            let detected = detect_format(&bytes);
            assert_eq!(detected.format, format);
            assert_eq!(detected.format.label(), label);
            assert!(!detected.is_supported());
            assert!(detected.unsupported_reason().is_some());
        }

        let tiny = detect_format(&[0x23, 0x00]);
        assert_eq!(tiny.format, FaceFormat::Unknown);
        assert_eq!(tiny.magic_hex(), "23 00");
        assert!(!tiny.is_supported());
        assert!(tiny.unsupported_reason().unwrap().contains("2 byte"));
    }

    #[test]
    fn cross_checks_agreeing_and_disagreeing_samples() {
        let good = pack_23(240, 296);
        let samples = vec![
            observation(1, &good, Some(good.len() as u64)),
            observation(2, &good, Some(good.len() as u64 + 1)),
        ];
        match cross_check(&samples) {
            Consensus::Agree {
                format,
                canvas,
                supported,
                reason,
                size_mismatches,
            } => {
                assert_eq!(format, FaceFormat::JieLiV0);
                assert_eq!(canvas, Some(SUPPORTED_CANVAS));
                assert!(supported);
                assert_eq!(reason, None);
                assert_eq!(size_mismatches, 1);
            }
            other => panic!("unexpected consensus: {other:?}"),
        }

        let small = pack_23(240, 284);
        let samples = vec![observation(1, &small, None), observation(2, &small, None)];
        match cross_check(&samples) {
            Consensus::Agree {
                format,
                canvas,
                supported,
                reason,
                ..
            } => {
                assert_eq!(format, FaceFormat::JieLiV0);
                assert_eq!(canvas.unwrap().height, 284);
                assert!(!supported);
                assert!(reason.unwrap().contains("240 × 296"));
            }
            other => panic!("unexpected consensus: {other:?}"),
        }

        let dawft = {
            let mut b = vec![0u8; 64];
            b[0] = 0x04;
            b
        };
        let samples = vec![
            observation(1, &good, None),
            observation(2, &dawft, None),
            observation(3, &good, None),
        ];
        match cross_check(&samples) {
            Consensus::Disagree {
                groups,
                size_mismatches,
            } => {
                assert_eq!(size_mismatches, 0);
                assert_eq!(groups.len(), 2);
                assert_eq!(groups[0].count, 2);
                assert_eq!(groups[1].format, FaceFormat::DawftA);
                assert!(groups[1].describe().contains("Type A"));
            }
            other => panic!("unexpected consensus: {other:?}"),
        }

        assert_eq!(cross_check(&[]), Consensus::Empty);
    }

    #[test]
    fn builds_safe_sample_file_names() {
        assert_eq!(
            sample_file_name(31968, "Light track"),
            "31968_Light_track.bin"
        );
        assert_eq!(sample_file_name(7, "  "), "7.bin");
        assert_eq!(sample_file_name(8, "a/b:c*?"), "8_a_b_c.bin");
        let long = "x".repeat(80);
        let name = sample_file_name(9, &long);
        assert!(name.len() <= 4 + 40 + 4);
        assert!(name.ends_with(".bin"));
    }

    #[test]
    fn shuffles_indices_and_preserves_them() {
        let a = shuffled_indices(20, 42);
        let b = shuffled_indices(20, 42);
        let c = shuffled_indices(20, 43);
        assert_eq!(a, b);
        assert_ne!(a, c);
        let mut sorted = a.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..20).collect::<Vec<_>>());
        assert_eq!(shuffled_indices(0, 1), Vec::<usize>::new());
    }
}
