//! Builder session state and project-level operations shared by the canvas,
//! sidebar, dialogs and actions.
//!
//! All edits flow through [`BuilderState::edit`] (immediate undo step) or an
//! explicit transaction (`begin_tx` / `edit` / `commit_tx`) for continuous
//! slider and canvas drags, so undo/redo covers every project mutation.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dawatchface_core::background::decode_source;
use dawatchface_core::face::{
    effective_font, element_colour, fit_to_canvas, layout_geometry, measure_element_geometry,
    new_time_element,
};
use dawatchface_core::fsutil::sha256_hex;
use dawatchface_core::fsutil::write_atomic;
use dawatchface_core::project::{
    Compatibility, Element, MAX_FONT_SIZE, MIN_FONT_SIZE, Project, TimeLayout, new_id,
};
use dawatchface_core::render::blend_over;
use dawatchface_core::store::ProjectStore;
use dawatchface_core::text::{BUILTIN_BOLD, FontStore, rasterise_digits};
use dawatchface_core::{CANVAS_H, CANVAS_W};
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::RgbaImage;

use crate::history::project_content_eq;
use crate::state::{BuilderState, Screen, ZOOM_MAX, ZOOM_MIN, ZoomMode, ZoomState};
use crate::theme;

/// Downscaled source preview texture (max 480 × 360, linear filtered).
pub fn make_source_texture(ctx: &egui::Context, name: &str, img: &RgbaImage) -> TextureHandle {
    let (w, h) = img.dimensions();
    let scale = (480.0 / w.max(1) as f32)
        .min(360.0 / h.max(1) as f32)
        .min(1.0);
    let tw = ((w as f32 * scale).round() as u32).max(1);
    let th = ((h as f32 * scale).round() as u32).max(1);
    let thumb = if (tw, th) == (w, h) {
        img.clone()
    } else {
        image::imageops::thumbnail(img, tw, th)
    };
    let ci = ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], thumb.as_raw());
    ctx.load_texture(name, ci, TextureOptions::LINEAR)
}

/// Blend each element's glyph cells over `rgb` in canvas coordinates, in
/// layer order. Mirrors the direct-composition pass in `core::face`.
pub fn compose_elements_into(
    project: &Project,
    fonts: &FontStore,
    digits: [u8; 4],
    rgb: &mut [u8],
) {
    let w = CANVAS_W as i32;
    let h = CANVAS_H as i32;
    if rgb.len() < (CANVAS_W * CANVAS_H * 3) as usize {
        return;
    }
    for el in &project.elements {
        if !el.is_digital_time() {
            continue;
        }
        let size = el.style.size_px;
        if !(MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&size) {
            continue;
        }
        let font = effective_font(project, el, fonts);
        let Ok(masks) = rasterise_digits(&font.bytes, size) else {
            continue;
        };
        let geom = layout_geometry(el.x, el.y, masks.w, masks.h, &el.time_spec());
        let colour = element_colour(el);
        let cw = masks.w as i32;
        let ch = masks.h as i32;
        for i in 0..4 {
            let digit = digits[i] as usize;
            let Some(mask) = masks.masks.get(digit) else {
                continue;
            };
            if mask.len() < (cw * ch) as usize {
                continue;
            }
            let (ox, oy) = geom.positions[i];
            for gy in 0..ch {
                let cy = oy + gy;
                if cy < 0 || cy >= h {
                    continue;
                }
                for gx in 0..cw {
                    let cx = ox + gx;
                    if cx < 0 || cx >= w {
                        continue;
                    }
                    let a = mask[(gy * cw + gx) as usize];
                    if a == 0 {
                        continue;
                    }
                    let at = ((cy * w + cx) * 3) as usize;
                    blend_over(&mut rgb[at..at + 3], colour, a);
                }
            }
        }
    }
}

/// Digits shown for the project preview time.
pub fn preview_digits(project: &Project) -> [u8; 4] {
    let (hh, mm) = project.preview_time_hm();
    [hh / 10, hh % 10, mm / 10, mm % 10]
}

impl BuilderState {
    /// Open a builder session for `project`. Fonts and the background source
    /// are loaded once from `store`; later changes are picked up by
    /// `reload_fonts` / `reload_background`.
    pub fn new(
        ctx: &egui::Context,
        store: &ProjectStore,
        project_id: String,
        project: Project,
        settings: &dawatchface_core::store::AppSettings,
    ) -> Self {
        let read_only = match project.compatibility() {
            Compatibility::Supported => None,
            Compatibility::ReadOnly(msg) => Some(msg),
        };
        let fonts = store.load_fonts(&project);
        let last_saved = crate::platform::parse_local(&project.updated_at);
        let zoom = match settings.zoom_mode.as_str() {
            "fit" | "" => ZoomState::default(),
            other => match other.parse::<f32>() {
                Ok(m) if m.is_finite() && (ZOOM_MIN..=ZOOM_MAX).contains(&m) => ZoomState {
                    mode: ZoomMode::Manual(m),
                    pan: eframe::egui::Vec2::ZERO,
                },
                _ => ZoomState::default(),
            },
        };
        let mut b = Self {
            project_id,
            project,
            read_only,
            fonts,
            bg_source: None,
            bg_source_error: None,
            bg_source_path: None,
            bg_source_tex: None,
            comp: None,
            comp_generation: 0,
            last_submitted_generation: 0,
            generation: 1,
            compute_due: Some(Instant::now()),
            preview_rgb: Vec::new(),
            live_dirty: true,
            preview_tex_dirty: true,
            face_tex: None,
            undo: crate::history::UndoStack::new(),
            tx_before: None,
            selection: None,
            hover: None,
            now: Instant::now(),
            save_due: None,
            saving: false,
            dirty: false,
            last_saved,
            save_error: None,
            last_thumb_hash: None,
            zoom,
            drag: None,
            guides: Vec::new(),
            panning: false,
            dialog: crate::state::BuilderDialog::None,
            computing_autofit: false,
            autofit_generation: None,
            autofit_then: None,
            auto_fit_message: None,
            // Every section starts collapsed each time the builder opens.
            sec_background: false,
            sec_elements: false,
            sec_fonts: false,
            rename_buf: None,
            rename_focus: false,
            el_rename_id: None,
            el_rename_buf: None,
            el_rename_focus: false,
            el_rename_error: None,
            el_fit_error: None,
            el_hex: None,
            bg_hex: None,
            preview_time_edit: None,
            preview_time_focus: false,
            font_error: None,
        };
        b.reload_background(ctx, store);
        b
    }

    // -- editing -----------------------------------------------------------

    /// Apply `f` to the project as one undoable change. Inside an open
    /// transaction (`tx_before` set) the undo step is deferred to
    /// `commit_tx`, coalescing many live updates into one history entry.
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut Project) -> R) -> R {
        let before = self.project.clone();
        let out = f(&mut self.project);
        if !project_content_eq(&before, &self.project) {
            if self.tx_before.is_none() {
                self.undo.push_snapshot(before, self.project.clone());
            }
            self.after_project_changed();
        }
        out
    }

    /// Same as [`Self::edit`]; named for continuous interactions.
    pub fn edit_live<R>(&mut self, f: impl FnOnce(&mut Project) -> R) -> R {
        self.edit(f)
    }

    /// Begin a coalesced edit (slider drag, canvas gesture).
    pub fn begin_tx(&mut self) {
        if self.tx_before.is_some() {
            self.commit_tx();
        }
        self.tx_before = Some(self.project.clone());
    }

    /// Finish a coalesced edit, recording one undo step if anything changed.
    pub fn commit_tx(&mut self) {
        if let Some(before) = self.tx_before.take() {
            self.undo.push_snapshot(before, self.project.clone());
        }
    }

    /// Mark dirty and schedule a debounced recompute + autosave.
    pub fn after_project_changed(&mut self) {
        self.generation = self.generation.wrapping_add(1).max(1);
        self.live_dirty = true;
        self.dirty = true;
        let now = Instant::now();
        self.compute_due = Some(now + Duration::from_millis(120));
        self.save_due = Some(now + Duration::from_millis(400));
    }

    pub fn undo(&mut self, ctx: &egui::Context, store: &ProjectStore) -> bool {
        self.commit_tx();
        let current = self.project.clone();
        if let Some(prev) = self.undo.undo(&current) {
            self.project = prev;
            self.after_history_restore(ctx, store);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self, ctx: &egui::Context, store: &ProjectStore) -> bool {
        self.commit_tx();
        let current = self.project.clone();
        if let Some(next) = self.undo.redo(&current) {
            self.project = next;
            self.after_history_restore(ctx, store);
            true
        } else {
            false
        }
    }

    fn after_history_restore(&mut self, ctx: &egui::Context, store: &ProjectStore) {
        if let Some(id) = &self.selection {
            if !self.project.elements.iter().any(|e| &e.id == id) {
                self.selection = None;
            }
        }
        self.hover = None;
        self.drag = None;
        self.guides.clear();
        self.el_hex = None;
        self.rename_buf = None;
        self.el_rename_id = None;
        self.el_rename_buf = None;
        self.el_rename_focus = false;
        self.el_rename_error = None;
        self.el_fit_error = None;
        self.font_error = None;
        self.reload_fonts(store);
        self.reload_background(ctx, store);
        self.auto_fit_message = None;
        self.after_project_changed();
    }

    // -- loaded assets -----------------------------------------------------

    pub fn reload_fonts(&mut self, store: &ProjectStore) {
        self.fonts = store.load_fonts(&self.project);
    }

    /// Re-read the background source when `background.image` changed (for
    /// example after undo/redo or loading a project with a missing asset).
    pub fn reload_background(&mut self, ctx: &egui::Context, store: &ProjectStore) {
        let rel = self.project.background.image.clone();
        if rel == self.bg_source_path {
            return;
        }
        self.bg_source_path = rel.clone();
        self.bg_source_tex = None;
        match rel {
            None => {
                self.bg_source = None;
                self.bg_source_error = None;
            }
            Some(_) => match store.load_background_source(&self.project) {
                Ok(Some(img)) => {
                    let img = Arc::new(img);
                    self.bg_source_tex = Some(make_source_texture(ctx, "bg_source_preview", &img));
                    self.bg_source = Some(img);
                    self.bg_source_error = None;
                }
                Ok(None) => {
                    self.bg_source = None;
                    self.bg_source_error = None;
                }
                Err(e) => {
                    self.bg_source = None;
                    self.bg_source_error = Some(e.to_string());
                }
            },
        }
    }

    /// Install a freshly imported background source (already archived and
    /// pointed to by `background.image`) without re-reading it from disk.
    pub fn set_bg_source(
        &mut self,
        ctx: &egui::Context,
        rel: Option<String>,
        img: Option<Arc<RgbaImage>>,
    ) {
        self.bg_source_path = rel;
        self.bg_source_error = None;
        self.bg_source_tex = img
            .as_ref()
            .map(|i| make_source_texture(ctx, "bg_source_preview", i));
        self.bg_source = img;
    }

    // -- live preview ------------------------------------------------------

    /// Recompose the live preview if an edit happened since the last frame.
    pub fn ensure_live_preview(&mut self) {
        let need = self.live_dirty || self.preview_rgb.len() != (CANVAS_W * CANVAS_H * 3) as usize;
        if !need {
            return;
        }
        self.recompose_preview();
        self.live_dirty = false;
        self.preview_tex_dirty = true;
    }

    /// Previous accepted processed background (or the solid fallback colour
    /// before the first computation) with the current elements blended on top.
    pub fn recompose_preview(&mut self) {
        let len = (CANVAS_W * CANVAS_H * 3) as usize;
        let fallback = {
            let raw =
                dawatchface_core::pixel::Rgb565::from_hex(&self.project.background.fallback_colour)
                    .unwrap_or(dawatchface_core::pixel::Rgb565::BLACK)
                    .to_rgb8();
            let mut v = Vec::with_capacity(len);
            for _ in 0..(CANVAS_W * CANVAS_H) {
                v.extend_from_slice(&raw);
            }
            v
        };
        let mut rgb = match &self.comp {
            Some(c) if c.bg_preview_rgb.len() == len => c.bg_preview_rgb.clone(),
            _ => fallback,
        };
        let digits = preview_digits(&self.project);
        compose_elements_into(&self.project, &self.fonts, digits, &mut rgb);
        self.preview_rgb = rgb;
    }

    /// Upload `preview_rgb` to the face texture when it changed.
    pub fn ensure_face_texture(&mut self, ctx: &egui::Context) {
        if self.preview_rgb.len() != (CANVAS_W * CANVAS_H * 3) as usize {
            return;
        }
        if self.face_tex.is_none() || self.preview_tex_dirty {
            let img =
                ColorImage::from_rgb([CANVAS_W as usize, CANVAS_H as usize], &self.preview_rgb);
            match &mut self.face_tex {
                Some(tex) => tex.set(img, TextureOptions::NEAREST),
                None => {
                    self.face_tex =
                        Some(ctx.load_texture("dawatchface_face", img, TextureOptions::NEAREST))
                }
            }
            self.preview_tex_dirty = false;
        }
    }
}

/// Clamp a top-left canvas position so a `bw × bh` box stays inside 240 × 296.
pub fn clamp_xy(bw: u32, bh: u32, x: i32, y: i32) -> (i32, i32) {
    let max_x = (CANVAS_W as i32 - bw as i32).max(0);
    let max_y = (CANVAS_H as i32 - bh as i32).max(0);
    (x.clamp(0, max_x), y.clamp(0, max_y))
}

fn unique_copy_name(project: &Project, source_name: &str) -> String {
    let first = format!("{source_name} copy");
    if !project.elements.iter().any(|e| e.name == first) {
        return first;
    }
    for n in 2..10_000 {
        let cand = format!("{source_name} copy {n}");
        if !project.elements.iter().any(|e| e.name == cand) {
            return cand;
        }
    }
    first
}

impl BuilderState {
    // -- element operations ------------------------------------------------

    /// Add a new Time element (auto-sized, centred), select it and return its id.
    pub fn add_time(&mut self) -> Option<String> {
        if self.read_only.is_some() {
            return None;
        }
        let el = new_time_element(&self.project, &self.fonts);
        let id = el.id.clone();
        self.edit(|p| {
            p.elements.push(el);
        });
        self.selection = Some(id.clone());
        self.el_hex = None;
        self.el_fit_error = None;
        self.el_rename_id = None;
        self.el_rename_buf = None;
        self.el_rename_error = None;
        self.rename_buf = None;
        Some(id)
    }

    pub fn delete_element(&mut self, id: &str) {
        if self.read_only.is_some() {
            return;
        }
        let exists = self.project.elements.iter().any(|e| e.id == id);
        if !exists {
            return;
        }
        self.edit(|p| p.elements.retain(|e| e.id != id));
        if self.selection.as_deref() == Some(id) {
            self.selection = None;
            self.el_hex = None;
            self.el_fit_error = None;
        }
        if self.el_rename_id.as_deref() == Some(id) {
            self.el_rename_id = None;
            self.el_rename_buf = None;
            self.el_rename_focus = false;
            self.el_rename_error = None;
        }
        if self.hover.as_deref() == Some(id) {
            self.hover = None;
        }
    }

    /// Duplicate an element offset by +8 px (clamped) directly above the
    /// original in the layer order. Selects the copy.
    pub fn duplicate_element(&mut self, id: &str) -> Option<String> {
        if self.read_only.is_some() {
            return None;
        }
        let src = self.project.elements.iter().find(|e| e.id == id)?.clone();
        let mut copy: Element = src.clone();
        copy.id = new_id();
        copy.name = unique_copy_name(&self.project, &src.name);
        if let Ok(geom) = measure_element_geometry(&self.project, &self.fonts, &src) {
            let (nx, ny) = clamp_xy(geom.bounds.2, geom.bounds.3, src.x + 8, src.y + 8);
            copy.x = nx;
            copy.y = ny;
        }
        let new_id = copy.id.clone();
        let src_id = id.to_string();
        self.edit(|p| {
            let idx = p
                .elements
                .iter()
                .position(|e| e.id == src_id)
                .map(|i| i + 1)
                .unwrap_or(p.elements.len());
            p.elements.insert(idx.min(p.elements.len()), copy);
        });
        self.selection = Some(new_id.clone());
        self.el_hex = None;
        self.el_fit_error = None;
        self.el_rename_id = None;
        self.el_rename_buf = None;
        self.el_rename_error = None;
        self.rename_buf = None;
        Some(new_id)
    }

    /// Move `id` one step toward the top (`up`) or bottom of the layer list.
    pub fn move_element_z(&mut self, id: &str, up: bool) -> bool {
        if self.read_only.is_some() {
            return false;
        }
        let Some(i) = self.project.elements.iter().position(|e| e.id == id) else {
            return false;
        };
        let len = self.project.elements.len();
        let j = if up {
            if i + 1 >= len {
                return false;
            }
            i + 1
        } else {
            if i == 0 {
                return false;
            }
            i - 1
        };
        self.edit(|p| {
            if j < p.elements.len() {
                p.elements.swap(i, j);
            }
        });
        true
    }

    /// **Fit to canvas** for the selected element: largest font size ≤ the
    /// current size that fits inside 240 × 296, then clamp the position.
    pub fn fit_element_to_canvas(&mut self, id: &str) -> Result<u32, String> {
        if self.read_only.is_some() {
            return Err("Read-only projects cannot be edited.".to_string());
        }
        let Some(src) = self.project.elements.iter().find(|e| e.id == id).cloned() else {
            return Err("Element not found.".to_string());
        };
        let mut el = src;
        match fit_to_canvas(&self.project, &self.fonts, &mut el) {
            Ok(size) => {
                let (x, y, s) = (el.x, el.y, el.style.size_px);
                self.edit(|p| {
                    if let Some(e) = p.elements.iter_mut().find(|e| e.id == id) {
                        e.x = x;
                        e.y = y;
                        e.style.size_px = s;
                    }
                });
                Ok(size)
            }
            Err(e) => Err(format!(
                "The time cannot fit on the canvas with the current gaps: {e}"
            )),
        }
    }

    /// Selected element's current measured geometry, if it can be measured.
    pub fn selected_geometry(&self) -> Option<dawatchface_core::face::ElementGeometry> {
        let el = self.selected_element()?;
        measure_element_geometry(&self.project, &self.fonts, el).ok()
    }

    /// Update the arrangement for `id`, re-clamping size and position so the
    /// element stays inside the canvas when possible.
    pub fn set_layout(&mut self, id: &str, layout: TimeLayout) {
        let Some(src) = self.project.elements.iter().find(|e| e.id == id).cloned() else {
            return;
        };
        if src.time_spec().layout == layout {
            return;
        }
        let mut el = src.clone();
        let mut spec = el.time.clone().unwrap_or_default();
        spec.layout = layout;
        el.time = Some(spec);
        let _ = dawatchface_core::face::reclamp_element(&self.project, &self.fonts, &mut el);
        let (x, y, s, time) = (el.x, el.y, el.style.size_px, el.time.clone());
        self.edit(|p| {
            if let Some(e) = p.elements.iter_mut().find(|e| e.id == id) {
                e.x = x;
                e.y = y;
                e.style.size_px = s;
                if let Some(t) = time.clone() {
                    e.time = Some(t);
                }
            }
        });
    }

    /// Change digit gap / colon gap for `id` (clamped 0–40) and re-clamp.
    pub fn set_gaps(&mut self, id: &str, digit_gap: Option<u32>, colon_gap: Option<u32>) {
        let Some(src) = self.project.elements.iter().find(|e| e.id == id).cloned() else {
            return;
        };
        let mut el = src;
        let mut spec = el.time_spec();
        if let Some(dg) = digit_gap {
            spec.digit_gap = dg.min(40);
        }
        if let Some(cg) = colon_gap {
            spec.colon_gap = cg.min(40);
        }
        if spec.layout == el.time_spec().layout
            && spec.digit_gap == el.time_spec().digit_gap
            && spec.colon_gap == el.time_spec().colon_gap
        {
            return;
        }
        el.time = Some(spec);
        let _ = dawatchface_core::face::reclamp_element(&self.project, &self.fonts, &mut el);
        let (x, y, s, time) = (el.x, el.y, el.style.size_px, el.time.clone());
        self.edit(|p| {
            if let Some(e) = p.elements.iter_mut().find(|e| e.id == id) {
                e.x = x;
                e.y = y;
                e.style.size_px = s;
                e.time = time.clone();
            }
        });
    }
}

impl crate::WatchFaceApp {
    // -- navigation --------------------------------------------------------

    /// Load a project from the store and open it in the Builder.
    pub fn open_project(&mut self, ctx: &egui::Context, id: &str) {
        let loaded = match self.store.as_ref() {
            Some(store) => store.load(id),
            None => {
                let detail = self.startup_error.clone();
                self.toast_error("The project folder is not available", detail);
                return;
            }
        };
        let store = match self.store.as_ref() {
            Some(s) => s,
            None => return,
        };
        match loaded {
            Ok(loaded) => {
                let b =
                    BuilderState::new(ctx, store, id.to_string(), loaded.project, &self.settings);
                for n in &loaded.notices {
                    log::info!("project {id}: {n}");
                }
                let ro = b.read_only.clone();
                let missing_bg = b.bg_source_error.clone();
                self.builder = Some(b);
                self.screen = Screen::Builder;
                if let Some(msg) = ro {
                    self.toast_info(msg);
                } else if let Some(err) = missing_bg {
                    self.toast_error(
                        "The background image could not be loaded",
                        Some(format!("{err}. Pick the image again or use a flat colour.")),
                    );
                }
            }
            Err(e) => {
                let msg = e.to_string();
                self.toast_error("Could not open the project", Some(msg));
                self.refresh_library(ctx);
            }
        }
    }

    /// Save and return to the Library. Stays in the Builder when the save fails
    /// so pending changes are not lost.
    pub fn leave_builder(&mut self, ctx: &egui::Context) {
        if self.builder.is_none() {
            return;
        }
        if !self.save_builder_now() {
            return;
        }
        self.remember_builder_settings();
        self.builder = None;
        self.screen = Screen::Library;
        self.library.tab = crate::state::LibraryTab::Projects;
        self.refresh_library(ctx);
    }

    fn remember_builder_settings(&mut self) {
        if let Some(b) = self.builder.as_ref() {
            self.settings.zoom_mode = match b.zoom.mode {
                ZoomMode::Fit => "fit".to_string(),
                ZoomMode::Manual(m) => format!("{m}"),
            };
        }
    }

    pub fn undo_builder(&mut self, ctx: &egui::Context) {
        let Some(store) = self.store.clone() else {
            return;
        };
        if let Some(b) = self.builder.as_mut() {
            if b.undo(ctx, &store) {
                log::debug!("undo -> {} history entries left", b.undo.undo_len());
            }
        }
    }

    pub fn redo_builder(&mut self, ctx: &egui::Context) {
        let Some(store) = self.store.clone() else {
            return;
        };
        if let Some(b) = self.builder.as_mut() {
            if b.redo(ctx, &store) {
                log::debug!("redo -> {} redo entries left", b.undo.redo_len());
            }
        }
    }

    // -- builder screen ----------------------------------------------------

    pub fn show_builder(&mut self, ui: &mut egui::Ui) {
        if self.builder.is_none() {
            self.screen = Screen::Library;
            self.show_library(ui);
            return;
        }
        let ctx = ui.ctx().clone();
        if let Some(b) = self.builder.as_mut() {
            b.ensure_live_preview();
            b.ensure_face_texture(&ctx);
        }

        let sb_default = self.settings.sidebar_width.clamp(300.0, 480.0);
        let panel = egui::Panel::left("builder_sidebar")
            .resizable(true)
            .default_size(sb_default)
            .size_range(300.0..=480.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin::ZERO),
            )
            .show(ui, |ui| self.show_sidebar(ui));
        let width = panel.response.rect.width();
        if width >= 300.0 && (width - self.settings.sidebar_width).abs() > 0.05 {
            self.settings.sidebar_width = width.clamp(300.0, 480.0);
        }
        let pending = panel.inner;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::ZERO),
            )
            .show(ui, |ui| {
                self.show_canvas(ui);
            });

        if let Some(kind) = pending {
            self.run_action(&ctx, kind);
        }
        self.show_builder_dialogs(&ctx);
    }

    // -- background / font asset operations --------------------------------

    /// Copy the current background asset to a content-addressed file name so
    /// later imports and undo/redo can never clobber it, and rewrite every
    /// reference (live project, pending transaction, undo/redo snapshots).
    fn archive_current_background_asset(&mut self) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        let Some(old_rel) = b.project.background.image.clone() else {
            return;
        };
        if old_rel.starts_with("assets/bg-") {
            return;
        }
        let dir = store.project_dir(&b.project_id);
        let old_path = dir.join(&old_rel);
        let Ok(bytes) = std::fs::read(&old_path) else {
            return;
        };
        let sha = sha256_hex(&bytes);
        let ext = old_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_else(|| "png".to_string());
        let new_rel = format!("assets/bg-{}.{}", &sha[..12.min(sha.len())], ext);
        let new_path = dir.join(&new_rel);
        if !new_path.exists() {
            if let Err(e) = write_atomic(&new_path, &bytes) {
                log::warn!("could not archive background asset: {e}");
                return;
            }
        }
        let old_rel_c = old_rel.clone();
        let new_rel_c = new_rel.clone();
        let rewrite = move |p: &mut Project| {
            if p.background.image.as_deref() == Some(old_rel_c.as_str()) {
                p.background.image = Some(new_rel_c.clone());
            }
        };
        rewrite(&mut b.project);
        if let Some(tx) = b.tx_before.as_mut() {
            rewrite(tx);
        }
        b.undo.rewrite_all(rewrite);
    }

    /// Import a background image file into the open project.
    pub fn import_background_from_path(&mut self, ctx: &egui::Context, path: &Path) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let Some(pid) = self.builder.as_ref().map(|b| b.project_id.clone()) else {
            return;
        };
        if self.builder.as_ref().is_some_and(|b| b.read_only.is_some()) {
            self.toast_info("Read-only projects cannot be edited.");
            return;
        }
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                self.toast_error(
                    "Could not read the background image",
                    Some(format!("{}: {e}", path.display())),
                );
                return;
            }
        };
        let img = match decode_source(&bytes) {
            Ok(i) => i,
            Err(e) => {
                self.toast_error(
                    "That file is not a usable image",
                    Some(format!("{}: {e}", path.display())),
                );
                return;
            }
        };
        self.archive_current_background_asset();
        let rel = match store.import_background(&pid, path) {
            Ok(r) => r,
            Err(e) => {
                self.toast_error("Could not import the background image", Some(e.to_string()));
                return;
            }
        };
        // Content-address the freshly imported file.
        let dir = store.project_dir(&pid);
        let new_rel = match std::fs::read(dir.join(&rel)) {
            Ok(b) => {
                let sha = sha256_hex(&b);
                let ext = Path::new(&rel)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .unwrap_or_else(|| "png".to_string());
                let nr = format!("assets/bg-{}.{}", &sha[..12.min(sha.len())], ext);
                if nr != rel {
                    let np = dir.join(&nr);
                    if !np.exists() {
                        if let Err(e) = write_atomic(&np, &b) {
                            log::warn!("could not store content-addressed background: {e}");
                        }
                    }
                }
                nr
            }
            Err(_) => rel.clone(),
        };
        let img = Arc::new(img);
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        b.set_bg_source(ctx, Some(new_rel.clone()), Some(img));
        b.bg_hex = None;
        b.edit(|p| {
            ProjectStore::reset_background_for_import(p, new_rel);
        });
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "image".to_string());
        self.settings.last_import_dir = path.parent().map(|p| p.to_string_lossy().to_string());
        self.toast_success(format!("Background imported from {name}."));
    }

    /// Return to the solid fallback colour background.
    pub fn remove_background(&mut self) {
        let Some(b) = self.builder.as_mut() else {
            return;
        };
        if b.read_only.is_some() || b.project.background.image.is_none() {
            return;
        }
        b.edit(|p| {
            p.background.image = None;
        });
        b.set_bg_source_from_none();
    }

    /// Import a custom font into the open project.
    pub fn import_font_from_path(&mut self, _ctx: &egui::Context, path: &Path) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let Some(pid) = self.builder.as_ref().map(|b| b.project_id.clone()) else {
            return;
        };
        if self.builder.as_ref().is_some_and(|b| b.read_only.is_some()) {
            self.toast_info("Read-only projects cannot be edited.");
            return;
        }
        enum Outcome {
            Imported(String),
            Duplicate(String),
            Failed(String),
        }
        let outcome = match store.import_font(&pid, path) {
            Ok(cf) => {
                let name = cf.name.clone();
                if let Some(b) = self.builder.as_mut() {
                    let duplicate = b.project.fonts.custom.iter().any(|c| c.id == cf.id);
                    if duplicate {
                        b.font_error = None;
                        b.reload_fonts(&store);
                        Outcome::Duplicate(name)
                    } else {
                        b.edit(|p| {
                            p.fonts.custom.push(cf);
                        });
                        b.font_error = None;
                        b.reload_fonts(&store);
                        Outcome::Imported(name)
                    }
                } else {
                    return;
                }
            }
            Err(e) => {
                let msg = e.to_string();
                if let Some(b) = self.builder.as_mut() {
                    b.font_error = Some(msg.clone());
                }
                Outcome::Failed(msg)
            }
        };
        match outcome {
            Outcome::Imported(name) => {
                self.settings.last_import_dir =
                    path.parent().map(|p| p.to_string_lossy().to_string());
                self.toast_success(format!("Font '{name}' imported."));
            }
            Outcome::Duplicate(name) => {
                self.toast_info(format!(
                    "Font '{name}' is already imported in this project."
                ));
            }
            Outcome::Failed(msg) => {
                self.toast_error("Could not import the font", Some(msg));
            }
        }
    }

    /// Remove an imported font from the project. Elements that referenced it
    /// (and the face font, if it was selected) fall back to the bundled font.
    pub fn remove_font(&mut self, font_id: &str) {
        let store = self.store.clone();
        let mut toast: Option<String> = None;
        if let Some(b) = self.builder.as_mut() {
            if b.read_only.is_some() {
                return;
            }
            let Some(cf) = b
                .project
                .fonts
                .custom
                .iter()
                .find(|c| c.id == font_id)
                .cloned()
            else {
                return;
            };
            let face_uses = b.project.fonts.face_font == cf.id;
            let el_uses = b
                .project
                .elements
                .iter()
                .filter(|e| e.style.font.as_deref() == Some(font_id))
                .count();
            let fid = font_id.to_string();
            let fallback = BUILTIN_BOLD.to_string();
            b.edit(|p| {
                if face_uses {
                    p.fonts.face_font = fallback.clone();
                }
                for e in p.elements.iter_mut() {
                    if e.style.font.as_deref() == Some(fid.as_str()) {
                        e.style.font = None;
                    }
                }
                p.fonts.custom.retain(|c| c.id != fid);
            });
            if let Some(store) = &store {
                b.reload_fonts(store);
            }
            b.font_error = None;
            if face_uses || el_uses > 0 {
                let mut parts: Vec<String> = Vec::new();
                if face_uses {
                    parts.push("the face font".to_string());
                }
                if el_uses > 0 {
                    parts.push(format!(
                        "{el_uses} element{}",
                        if el_uses == 1 { "" } else { "s" }
                    ));
                }
                toast = Some(format!(
                    "Font '{}' removed; {} now use Google Sans Bold.",
                    cf.name,
                    parts.join(" and ")
                ));
            } else {
                toast = Some(format!("Font '{}' removed.", cf.name));
            }
        }
        if let Some(msg) = toast {
            self.toast_info(msg);
        }
    }

    /// Change the face font (none-inheriting elements update immediately).
    pub fn set_face_font(&mut self, font_id: &str) {
        if let Some(b) = self.builder.as_mut() {
            if b.read_only.is_some() {
                return;
            }
            if !b.fonts.contains(font_id) {
                return;
            }
            let fid = font_id.to_string();
            if b.project.fonts.face_font != fid {
                b.edit(|p| {
                    p.fonts.face_font = fid;
                });
            }
        }
    }
}

impl BuilderState {
    /// Clear loaded background state after switching to the flat fallback.
    pub fn set_bg_source_from_none(&mut self) {
        self.bg_source_path = None;
        self.bg_source = None;
        self.bg_source_error = None;
        self.bg_source_tex = None;
    }
}
