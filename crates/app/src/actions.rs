//! Export / Render / Upload actions and the Auto-fit trigger.
//!
//! Every action flushes pending saves, runs the full encoder + validator
//! synchronously from the current project state and refuses to write anything
//! when issues are found, showing the issues dialog instead.

use std::path::Path;

use dawatchface_core::fsutil::{sanitise_file_name, sha256_hex, short_hash, write_atomic};
use dawatchface_core::render::encode_png_rgb;
use dawatchface_core::{CANVAS_H, CANVAS_W};
use eframe::egui;

use crate::WatchFaceApp;
use crate::state::{ActionKind, BuilderDialog, BuilderState};
use crate::worker::AutoFitRequest;

impl WatchFaceApp {
    /// Run Export, Render or Upload from the current builder state.
    pub fn run_action(&mut self, _ctx: &egui::Context, kind: ActionKind) {
        let (read_only, project_id, project_name, preview_time) = match self.builder.as_ref() {
            Some(b) => (
                b.read_only.clone(),
                b.project_id.clone(),
                b.project.name.clone(),
                b.project.preview_time_hm(),
            ),
            None => {
                self.toast_info("Open a project before exporting, rendering or uploading.");
                return;
            }
        };
        if let Some(reason) = read_only {
            self.toast_error("This project is read-only", Some(reason));
            return;
        }

        // Flush pending edits first.
        let _ = self.save_builder_now();

        // Upload is gated until the BLE transfer protocol is implemented and
        // verified. The action bar button is disabled in this build; refuse any
        // other entry point without opening a dialog or sending anything.
        if kind == ActionKind::Upload && !dawatchface_ble::upload_supported() {
            self.toast_info("Bluetooth upload is not available in this build.");
            return;
        }

        let Some(store) = self.store.clone() else {
            return;
        };
        let Some(b) = self.builder.as_mut() else {
            return;
        };

        // Fresh synchronous pipeline (never trust the cached `comp`).
        let comp = store.compute(&b.project, preview_time);
        let now_ready = comp.is_ready();
        let issues = comp.issues.clone();
        let face_rgb = comp.face_rgb.clone();
        let thumb_rgb = comp.thumb_rgb.clone();
        let pack = comp.pack.clone();
        let pack_sha = comp.pack_sha256.clone();
        let generation = b.generation;

        // Publish the fresh result so the canvas and status strip agree with
        // what the action saw. This supersedes any queued or in-flight compute.
        b.comp = Some(Box::new(comp));
        b.comp_generation = generation;
        b.last_submitted_generation = generation;
        b.compute_due = None;
        b.preview_rgb = face_rgb.clone();
        b.preview_tex_dirty = true;
        b.live_dirty = false;
        b.auto_fit_message = None;

        if now_ready {
            let hash = sha256_hex(&thumb_rgb);
            if b.last_thumb_hash.as_deref() != Some(hash.as_str()) {
                match store.write_thumbnail(&b.project_id, &thumb_rgb) {
                    Ok(()) => b.last_thumb_hash = Some(hash),
                    Err(e) => log::warn!("could not write thumbnail: {e}"),
                }
            }
        }

        let Some(pack) = pack.filter(|_| now_ready) else {
            if issues.is_empty() {
                b.dialog = BuilderDialog::None;
                self.toast_error(
                    "Nothing was written",
                    Some("The encoder did not produce a pack for this project.".to_string()),
                );
                return;
            }
            let offer_auto_fit = BuilderState::only_background_blocker(&issues);
            b.dialog = BuilderDialog::Issues {
                heading: kind.heading().to_string(),
                issues,
                offer_auto_fit,
                action: Some(kind),
                message: None,
            };
            return;
        };

        match kind {
            ActionKind::Export => {
                let default_name =
                    format!("{}.bin", sanitise_file_name(&project_name, "watchface"));
                let start_dir = self
                    .settings
                    .last_export_dir
                    .clone()
                    .filter(|d| !d.is_empty() && Path::new(d).is_dir())
                    .or_else(|| {
                        self.store
                            .as_ref()
                            .map(|s| s.project_dir(&project_id))
                            .filter(|p| p.is_dir())
                            .map(|p| p.to_string_lossy().to_string())
                    });
                let mut dlg = rfd::FileDialog::new()
                    .set_title("Export watch face")
                    .add_filter("Watch face (*.bin)", &["bin"])
                    .set_file_name(&default_name);
                if let Some(dir) = start_dir {
                    dlg = dlg.set_directory(dir);
                }
                let Some(mut path) = dlg.save_file() else {
                    return;
                };
                if !has_extension(&path, "bin") {
                    path.set_extension("bin");
                }
                if let Err(e) = write_atomic(&path, &pack) {
                    self.toast_error(
                        "Could not write the watch face",
                        Some(format!("{}: {e}", path.display())),
                    );
                    return;
                }
                let sha = pack_sha.unwrap_or_else(|| sha256_hex(&pack));
                self.remember_dir(path.parent(), true);
                let file_name = file_name_of(&path, &default_name);
                self.toast_success_with_sha_and_path(
                    format!("Exported {file_name}"),
                    Some(format!(
                        "{} bytes · SHA-256 {}",
                        format_bytes(pack.len()),
                        short_hash(&sha)
                    )),
                    sha,
                    path,
                );
            }

            ActionKind::Render => {
                let default_name = format!(
                    "{}_preview.png",
                    sanitise_file_name(&project_name, "watchface")
                );
                let start_dir = self
                    .settings
                    .last_render_dir
                    .clone()
                    .filter(|d| !d.is_empty() && Path::new(d).is_dir())
                    .or_else(|| {
                        self.store
                            .as_ref()
                            .map(|s| s.project_dir(&project_id))
                            .filter(|p| p.is_dir())
                            .map(|p| p.to_string_lossy().to_string())
                    });
                let mut dlg = rfd::FileDialog::new()
                    .set_title("Render preview PNG")
                    .add_filter("PNG image (*.png)", &["png"])
                    .set_file_name(&default_name);
                if let Some(dir) = start_dir {
                    dlg = dlg.set_directory(dir);
                }
                let Some(mut path) = dlg.save_file() else {
                    return;
                };
                if !has_extension(&path, "png") {
                    path.set_extension("png");
                }
                let png = match encode_png_rgb(&face_rgb, CANVAS_W, CANVAS_H) {
                    Ok(p) => p,
                    Err(e) => {
                        self.toast_error("Could not encode the preview PNG", Some(e));
                        return;
                    }
                };
                if let Err(e) = write_atomic(&path, &png) {
                    self.toast_error(
                        "Could not write the preview PNG",
                        Some(format!("{}: {e}", path.display())),
                    );
                    return;
                }
                self.remember_dir(path.parent(), false);
                let file_name = file_name_of(&path, &default_name);
                let (hh, mm) = preview_time;
                self.toast_success_with_path(
                    format!("Rendered {file_name}"),
                    Some(format!(
                        "{CANVAS_W} × {CANVAS_H} px PNG · shows the watch face at {hh:02}:{mm:02}"
                    )),
                    path,
                );
            }

            ActionKind::Upload => {
                // Only reachable once `upload_supported()` is true; the
                // transfer stage is wired up together with the BLE transport.
                self.toast_info("Bluetooth upload is not available in this build.");
            }
        }
    }

    /// Start an Auto-fit background search. When `then` is set, a successful
    /// search immediately reruns that action (handled in `tick`).
    pub fn auto_fit_from_ui(&mut self, ctx: &egui::Context, then: Option<ActionKind>) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        if b.read_only.is_some() || b.computing_autofit {
            return;
        }
        b.computing_autofit = true;
        b.autofit_generation = Some(b.generation);
        b.autofit_then = then;
        b.auto_fit_message = None;
        let req = AutoFitRequest {
            generation: b.generation,
            project: b.project.clone(),
            source: b.bg_source.clone(),
        };
        self.autofit_worker.submit(req);
        ctx.request_repaint();
    }

    /// Remember the folder of the last export / render and persist settings.
    fn remember_dir(&mut self, dir: Option<&Path>, export: bool) {
        let Some(dir) = dir.filter(|d| !d.as_os_str().is_empty()) else {
            return;
        };
        let dir = dir.to_string_lossy().to_string();
        if export {
            self.settings.last_export_dir = Some(dir);
        } else {
            self.settings.last_render_dir = Some(dir);
        }
        if let Some(store) = &self.store {
            if let Err(e) = store.save_settings(&self.settings) {
                log::warn!("could not save settings: {e}");
            }
        }
    }
}

fn has_extension(path: &Path, ext: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

fn file_name_of(path: &Path, fallback: &str) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

/// Group digits with commas: 122244 -> "122,244".
fn format_bytes(n: usize) -> String {
    let digits = n.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    let len = digits.len();
    for (i, ch) in digits.chars().enumerate() {
        if i != 0 && (len - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_grouping() {
        assert_eq!(format_bytes(0), "0");
        assert_eq!(format_bytes(999), "999");
        assert_eq!(format_bytes(1000), "1,000");
        assert_eq!(format_bytes(122244), "122,244");
        assert_eq!(format_bytes(1234567), "1,234,567");
    }

    #[test]
    fn extension_detection() {
        assert!(has_extension(Path::new("C:/x/face.BIN"), "bin"));
        assert!(!has_extension(Path::new("C:/x/face"), "bin"));
        assert!(!has_extension(Path::new("C:/x/face.png"), "bin"));
    }
}
