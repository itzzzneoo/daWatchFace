//! daWatchFace - desktop builder for smartwatch watch faces.
//! This crate contains the eframe/egui GUI.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod builder;
mod canvas;
mod dialogs;
mod history;
mod library;
mod platform;
mod sidebar;
mod state;
mod store_check;
mod theme;
mod worker;

use std::time::{Duration, Instant};

use chrono::Local;
use dawatchface_core::fsutil::sha256_hex;
use dawatchface_core::store::{AppSettings, ProjectStore};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Margin, Order, RichText, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2,
};

use crate::state::*;
use crate::store_check::{CheckEvent, StoreCheckWorker};
use crate::theme::{BtnKind, Icon, Weight};
use crate::worker::{AutoFitWorker, ComputeRequest, ComputeWorker};

pub struct WatchFaceApp {
    pub store: Option<ProjectStore>,
    pub startup_error: Option<String>,
    pub settings: AppSettings,
    pub screen: Screen,
    pub library: LibraryState,
    pub builder: Option<BuilderState>,
    pub toasts: Vec<Toast>,
    pub next_toast_id: u64,
    pub compute_worker: ComputeWorker,
    pub autofit_worker: AutoFitWorker,
    pub store_check_worker: StoreCheckWorker,
    pub was_focused: bool,
}

fn main() -> eframe::Result {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("warn,dawatchface_app=info"),
    )
    .format_timestamp_secs()
    .try_init()
    .ok();

    let store_result = ProjectStore::open_default().map_err(|e| e.to_string());
    let mut settings = match &store_result {
        Ok(store) => store.load_settings(),
        Err(_) => AppSettings::default(),
    };
    settings.sidebar_width = if settings.sidebar_width.is_finite() {
        settings.sidebar_width.clamp(300.0, 480.0)
    } else {
        340.0
    };
    let width = if settings.window_width.is_finite() {
        settings.window_width.clamp(1024.0, 6000.0)
    } else {
        1280.0
    };
    let height = if settings.window_height.is_finite() {
        settings.window_height.clamp(700.0, 4000.0)
    } else {
        820.0
    };
    let maximized = settings.maximized;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("daWatchFace")
            .with_icon(theme::app_icon(256))
            .with_inner_size([width, height])
            .with_min_inner_size([1024.0, 700.0])
            .with_maximized(maximized),
        ..Default::default()
    };

    let settings_for_app = settings.clone();
    eframe::run_native(
        "daWatchFace",
        options,
        Box::new(move |cc| {
            Ok(Box::new(WatchFaceApp::new(
                cc,
                store_result,
                settings_for_app,
            )))
        }),
    )
}

impl WatchFaceApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        store_result: Result<ProjectStore, String>,
        settings: AppSettings,
    ) -> Self {
        theme::install(&cc.egui_ctx);
        let (store, startup_error) = match store_result {
            Ok(s) => (Some(s), None),
            Err(e) => (
                None,
                Some(format!("Could not open the project data folder: {e}")),
            ),
        };
        let mut app = Self {
            store,
            startup_error,
            settings,
            screen: Screen::Library,
            library: LibraryState::default(),
            builder: None,
            toasts: Vec::new(),
            next_toast_id: 1,
            compute_worker: ComputeWorker::spawn(cc.egui_ctx.clone()),
            autofit_worker: AutoFitWorker::spawn(cc.egui_ctx.clone()),
            store_check_worker: StoreCheckWorker::spawn(cc.egui_ctx.clone()),
            was_focused: true,
        };
        app.refresh_library(&cc.egui_ctx);
        app.screen = Screen::Library;
        app
    }

    // -- toasts -------------------------------------------------------------

    fn toast_id(&mut self) -> u64 {
        let id = self.next_toast_id;
        self.next_toast_id = self.next_toast_id.wrapping_add(1).max(1);
        id
    }

    pub fn toast_success(&mut self, message: impl Into<String>) {
        let id = self.toast_id();
        self.toasts.push(Toast {
            id,
            kind: ToastKind::Success,
            message: message.into(),
            detail: None,
            sha: None,
            path: None,
            retry: None,
            created: Instant::now(),
        });
    }

    pub fn toast_success_with_sha(
        &mut self,
        message: impl Into<String>,
        detail: Option<String>,
        sha: String,
    ) {
        let id = self.toast_id();
        self.toasts.push(Toast {
            id,
            kind: ToastKind::Success,
            message: message.into(),
            detail,
            sha: Some(sha),
            path: None,
            retry: None,
            created: Instant::now(),
        });
    }

    pub fn toast_success_with_path(
        &mut self,
        message: impl Into<String>,
        detail: Option<String>,
        path: std::path::PathBuf,
    ) {
        let id = self.toast_id();
        self.toasts.push(Toast {
            id,
            kind: ToastKind::Success,
            message: message.into(),
            detail,
            sha: None,
            path: Some(path),
            retry: None,
            created: Instant::now(),
        });
    }

    /// Success toast offering both "Copy SHA-256" and "Show in folder".
    pub fn toast_success_with_sha_and_path(
        &mut self,
        message: impl Into<String>,
        detail: Option<String>,
        sha: String,
        path: std::path::PathBuf,
    ) {
        let id = self.toast_id();
        self.toasts.push(Toast {
            id,
            kind: ToastKind::Success,
            message: message.into(),
            detail,
            sha: Some(sha),
            path: Some(path),
            retry: None,
            created: Instant::now(),
        });
    }

    pub fn toast_info(&mut self, message: impl Into<String>) {
        let id = self.toast_id();
        self.toasts.push(Toast {
            id,
            kind: ToastKind::Info,
            message: message.into(),
            detail: None,
            sha: None,
            path: None,
            retry: None,
            created: Instant::now(),
        });
    }

    pub fn toast_error(&mut self, message: impl Into<String>, detail: Option<String>) -> u64 {
        let id = self.toast_id();
        self.toasts.push(Toast {
            id,
            kind: ToastKind::Error,
            message: message.into(),
            detail,
            sha: None,
            path: None,
            retry: None,
            created: Instant::now(),
        });
        id
    }

    fn toast_save_error(&mut self, detail: String) {
        let id = self.toast_id();
        self.toasts.push(Toast {
            id,
            kind: ToastKind::Error,
            message: "Could not save the project".to_string(),
            detail: Some(detail),
            sha: None,
            path: None,
            retry: Some(ToastRetry::Save),
            created: Instant::now(),
        });
    }

    fn show_toasts(&mut self, ctx: &egui::Context) {
        if self.toasts.is_empty() {
            return;
        }
        enum Action {
            Dismiss(u64),
            Copy(String),
            Reveal(std::path::PathBuf),
            RetrySave,
        }
        let mut actions: Vec<Action> = Vec::new();
        let toasts_snapshot: Vec<Toast> = self.toasts.clone();
        egui::Area::new(egui::Id::unique("dawatchface_toasts"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-16.0, -16.0))
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.with_layout(Layout::top_down(Align::Max), |ui| {
                    for toast in &toasts_snapshot {
                        let (bg, border, icon, icon_col) = match toast.kind {
                            ToastKind::Success => (
                                theme::ACCENT_SOFT,
                                Color32::from_rgb(0xB5, 0xCD, 0xF8),
                                Icon::Check,
                                theme::ACCENT,
                            ),
                            ToastKind::Error => (
                                theme::DANGER_SOFT,
                                Color32::from_rgb(0xF2, 0xB8, 0xB5),
                                Icon::Warning,
                                theme::DANGER,
                            ),
                            ToastKind::Info => {
                                (theme::CARD, theme::BORDER, Icon::Info, theme::MUTED)
                            }
                        };
                        egui::Frame::new()
                            .fill(bg)
                            .stroke(Stroke::new(1.0, border))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(12))
                            .shadow(egui::Shadow {
                                offset: [0, 6],
                                blur: 18,
                                spread: 0,
                                color: Color32::from_black_alpha(36),
                            })
                            .show(ui, |ui| {
                                ui.set_max_width(420.0);
                                ui.horizontal(|ui| {
                                    let (ir, _) =
                                        ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                    theme::paint_icon(ui.painter(), ir, icon, icon_col);
                                    ui.vertical(|ui| {
                                        ui.set_max_width(352.0);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&toast.message)
                                                    .font(theme::font_w(13.5, Weight::Medium))
                                                    .color(theme::TEXT),
                                            )
                                            .wrap(),
                                        );
                                        if let Some(detail) = &toast.detail {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(detail)
                                                        .font(theme::font(12.0))
                                                        .color(theme::MUTED),
                                                )
                                                .wrap(),
                                            );
                                        }
                                        if toast.sha.is_some()
                                            || toast.path.is_some()
                                            || toast.retry.is_some()
                                        {
                                            ui.add_space(2.0);
                                            ui.horizontal_wrapped(|ui| {
                                                if let Some(sha) = &toast.sha {
                                                    if theme::button(
                                                        ui,
                                                        Some(Icon::Copy),
                                                        "Copy SHA-256",
                                                        BtnKind::Secondary,
                                                    )
                                                    .clicked()
                                                    {
                                                        actions.push(Action::Copy(sha.clone()));
                                                    }
                                                }
                                                if let Some(path) = &toast.path {
                                                    if theme::button(
                                                        ui,
                                                        Some(Icon::Folder),
                                                        "Show in folder",
                                                        BtnKind::Secondary,
                                                    )
                                                    .clicked()
                                                    {
                                                        actions.push(Action::Reveal(path.clone()));
                                                    }
                                                }
                                                if toast.retry.is_some()
                                                    && theme::button(
                                                        ui,
                                                        Some(Icon::Check),
                                                        "Retry save",
                                                        BtnKind::Primary,
                                                    )
                                                    .clicked()
                                                {
                                                    actions.push(Action::RetrySave);
                                                }
                                            });
                                        }
                                    });
                                    if theme::icon_button(ui, Icon::Close, 22.0, "Dismiss")
                                        .clicked()
                                    {
                                        actions.push(Action::Dismiss(toast.id));
                                    }
                                });
                            });
                        ui.add_space(8.0);
                    }
                });
            });

        for action in actions {
            match action {
                Action::Dismiss(id) => self.toasts.retain(|t| t.id != id),
                Action::Copy(sha) => {
                    ctx.copy_text(sha);
                    self.toast_info("SHA-256 copied to the clipboard.");
                }
                Action::Reveal(path) => platform::reveal_in_folder(&path),
                Action::RetrySave => {
                    self.toasts.retain(|t| t.retry.is_none());
                    if self.save_builder_now() {
                        self.toast_success("Project saved.");
                    }
                }
            }
        }
    }

    // -- saving -------------------------------------------------------------

    /// Save the open project now (committing any pending transaction first).
    /// Returns true when nothing needed saving or the save succeeded.
    pub fn save_builder_now(&mut self) -> bool {
        let Some(store) = self.store.as_ref() else {
            return false;
        };
        let Some(b) = self.builder.as_mut() else {
            return true;
        };
        if b.read_only.is_some() {
            return true;
        }
        b.commit_tx();
        if !b.dirty && b.save_error.is_none() {
            b.save_due = None;
            return true;
        }
        b.saving = true;
        let id = b.project_id.clone();
        let result = store.save(&mut b.project);
        match result {
            Ok(()) => {
                b.saving = false;
                b.dirty = false;
                b.save_error = None;
                b.save_due = None;
                b.last_saved = Some(Local::now());
                // Keep the cached thumbnail current once a validated compute exists.
                if let Some(comp) = &b.comp {
                    if comp.is_ready() {
                        let hash = sha256_hex(&comp.thumb_rgb);
                        if b.last_thumb_hash.as_deref() != Some(hash.as_str()) {
                            match store.write_thumbnail(&id, &comp.thumb_rgb) {
                                Ok(()) => b.last_thumb_hash = Some(hash),
                                Err(e) => log::warn!("could not write thumbnail: {e}"),
                            }
                        }
                    }
                }
                true
            }
            Err(e) => {
                let msg = e.to_string();
                let is_new = b.save_error.as_deref() != Some(msg.as_str());
                b.saving = false;
                b.dirty = true;
                b.save_error = Some(msg.clone());
                b.save_due = None;
                if is_new {
                    log::error!("project save failed: {msg}");
                    self.toast_save_error(msg);
                }
                false
            }
        }
    }

    /// Flush everything on window close. Returns false if a project save
    /// failed and the window should stay open.
    fn flush_on_close(&mut self, ctx: &egui::Context) -> bool {
        let mut save_ok = true;
        if self.builder.is_some() {
            let store = self.store.as_ref();
            let Some(b) = self.builder.as_mut() else {
                return true;
            };
            if b.read_only.is_none() {
                b.commit_tx();
                if b.dirty {
                    if let Some(store) = store {
                        b.saving = true;
                        let id = b.project_id.clone();
                        match store.save(&mut b.project) {
                            Ok(()) => {
                                b.saving = false;
                                b.dirty = false;
                                b.save_error = None;
                                b.last_saved = Some(Local::now());
                                if let Some(comp) = &b.comp {
                                    if comp.is_ready() {
                                        let hash = sha256_hex(&comp.thumb_rgb);
                                        if b.last_thumb_hash.as_deref() != Some(hash.as_str())
                                            && store.write_thumbnail(&id, &comp.thumb_rgb).is_ok()
                                        {
                                            b.last_thumb_hash = Some(hash);
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                save_ok = false;
                                let msg = e.to_string();
                                b.saving = false;
                                b.save_error = Some(msg.clone());
                                self.toast_save_error(msg);
                            }
                        }
                    }
                }
            }
        }
        // Remember sidebar accordion state and window geometry.
        let (inner_rect, maximized) = ctx.input(|i| {
            let vp = i.viewport();
            (vp.inner_rect, vp.maximized)
        });
        if let Some(b) = &self.builder {
            self.settings.zoom_mode = match b.zoom.mode {
                ZoomMode::Fit => "fit".to_string(),
                ZoomMode::Manual(m) => format!("{m}"),
            };
        }
        if let Some(vp) = maximized {
            self.settings.maximized = vp;
        }
        if !self.settings.maximized {
            if let Some(r) = inner_rect {
                if r.width() >= 1024.0 && r.height() >= 700.0 {
                    self.settings.window_width = r.width();
                    self.settings.window_height = r.height();
                }
            }
        }
        if let Some(store) = &self.store {
            if let Err(e) = store.save_settings(&self.settings) {
                log::warn!("could not save settings: {e}");
            }
        }
        save_ok
    }

    // -- per-frame logic ----------------------------------------------------

    fn tick(&mut self, ctx: &egui::Context) {
        let now = Instant::now();

        // Library refresh when the window regains focus.
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused && !self.was_focused && self.screen == Screen::Library {
            self.refresh_library(ctx);
        }
        self.was_focused = focused;

        let mut need_save = false;
        let mut submit: Option<ComputeRequest> = None;
        if let Some(b) = self.builder.as_mut() {
            b.now = now;
            if let Some(due) = b.save_due {
                if now >= due {
                    b.save_due = None;
                    if b.dirty && b.read_only.is_none() {
                        need_save = true;
                    }
                }
            }
            if let Some(due) = b.compute_due {
                if now >= due {
                    b.compute_due = None;
                    if b.last_submitted_generation < b.generation {
                        submit = Some(ComputeRequest {
                            generation: b.generation,
                            project: b.project.clone(),
                            fonts: b.fonts.clone(),
                            source: b.bg_source.clone(),
                        });
                    }
                }
            }
        }
        if let Some(req) = submit {
            let generation = req.generation;
            self.compute_worker.submit(req);
            if let Some(b) = self.builder.as_mut() {
                b.last_submitted_generation = generation;
            }
        }
        if need_save {
            self.save_builder_now();
        }

        // Accept fresh compute results (drop stale generations).
        while let Some(done) = self.compute_worker.try_recv() {
            let Some(store) = self.store.clone() else {
                continue;
            };
            if let Some(b) = self.builder.as_mut() {
                if done.generation != b.generation || done.generation <= b.comp_generation {
                    continue;
                }
                let comp = done.comp;
                b.preview_rgb = comp.face_rgb.clone();
                b.live_dirty = false;
                b.preview_tex_dirty = true;
                b.live_dirty = false;
                b.comp_generation = done.generation;
                b.auto_fit_message = None;
                if comp.is_ready() && b.read_only.is_none() {
                    let hash = sha256_hex(&comp.thumb_rgb);
                    if b.last_thumb_hash.as_deref() != Some(hash.as_str()) {
                        match store.write_thumbnail(&b.project_id, &comp.thumb_rgb) {
                            Ok(()) => b.last_thumb_hash = Some(hash),
                            Err(e) => log::warn!("could not write thumbnail: {e}"),
                        }
                    }
                }
                b.comp = Some(comp);
            }
        }

        // Auto-fit results.
        let mut rerun: Option<ActionKind> = None;
        while let Some(done) = self.autofit_worker.try_recv() {
            if let Some(b) = self.builder.as_mut() {
                if b.autofit_generation != Some(done.generation) {
                    continue;
                }
                b.computing_autofit = false;
                b.autofit_generation = None;
                if done.generation == b.generation {
                    if let Some(found) = done.result {
                        let then = b.autofit_then.take();
                        b.auto_fit_message = None;
                        b.edit(|p| {
                            p.background.blur_sigma = found.blur_sigma as f64;
                            p.background.colours = found.colours;
                            p.background.dither = found.dither;
                        });
                        if let Some(action) = then {
                            b.dialog = BuilderDialog::None;
                            rerun = Some(action);
                        } else if matches!(b.dialog, BuilderDialog::Issues { .. }) {
                            // Auto-fit from an issues dialog with no follow-up
                            // action: the issues are resolved, so close it.
                            b.dialog = BuilderDialog::None;
                        }
                    } else {
                        b.autofit_then = None;
                        let msg = "Auto-fit could not find settings that fit within 64 KB. Try a simpler or smaller image, more blur, or fewer colours.";
                        b.auto_fit_message = Some(msg.to_string());
                        if let BuilderDialog::Issues { message, .. } = &mut b.dialog {
                            *message = Some(msg.to_string());
                        }
                    }
                } else {
                    b.autofit_then = None;
                    let msg =
                        "Auto-fit was ignored because the background changed while it was running.";
                    b.auto_fit_message = Some(msg.to_string());
                    if let BuilderDialog::Issues { message, .. } = &mut b.dialog {
                        *message = Some(msg.to_string());
                    }
                }
            }
        }
        if let Some(action) = rerun {
            self.run_action(ctx, action);
        }

        // Watch format store-check events.
        while let Some(event) = self.store_check_worker.try_recv() {
            let wf = &mut self.library.watch_format;
            match event {
                CheckEvent::Progress {
                    generation,
                    message,
                } => {
                    if wf.running && generation == wf.generation {
                        wf.progress = message;
                    }
                }
                CheckEvent::Done {
                    generation,
                    outcome,
                } => {
                    if generation == wf.generation {
                        wf.running = false;
                        wf.progress.clear();
                        wf.result = Some(outcome);
                    }
                }
            }
        }

        // Expire success/info toasts.
        let now = Instant::now();
        self.toasts.retain(|t| !t.is_expired(now));
    }

    fn schedule_repaint(&self, ctx: &egui::Context) {
        let mut wait: Option<Duration> = None;
        let mut merge = |d: Duration| {
            wait = Some(match wait {
                Some(w) => w.min(d),
                None => d,
            });
        };
        if let Some(b) = &self.builder {
            let now = Instant::now();
            if let Some(due) = b.compute_due {
                merge(due.saturating_duration_since(now));
            }
            if let Some(due) = b.save_due {
                merge(due.saturating_duration_since(now));
            }
            if b.is_computing() || b.computing_autofit {
                merge(Duration::from_millis(40));
            }
        }
        if self.toasts.iter().any(|t| t.kind != ToastKind::Error) {
            merge(Duration::from_millis(300));
        }
        if let Some(wait) = wait {
            ctx.request_repaint_after(wait.max(Duration::from_millis(10)));
        }
    }

    // -- top bar ------------------------------------------------------------

    fn show_top_bar(&mut self, ui: &mut Ui) {
        let bar_rect = ui.max_rect();
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            // Logo + wordmark
            let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
            theme::paint_logo(ui.painter(), logo_rect);
            ui.add_space(2.0);
            ui.add(egui::Label::new(
                RichText::new("daWatchFace")
                    .font(theme::font_w(18.0, Weight::Bold))
                    .color(theme::TEXT),
            ));

            // Right-side controls.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.screen != Screen::Builder {
                    return;
                }
                let mut leave = false;
                let mut rename_commit: Option<String> = None;
                let mut rename_cancel = false;
                let mut start_rename = false;
                if let Some(b) = self.builder.as_mut() {
                    if theme::button(ui, Some(Icon::Library), "Library", BtnKind::Secondary)
                        .on_hover_text("Save and return to the Library")
                        .clicked()
                    {
                        leave = true;
                    }
                    ui.add_space(4.0);

                    // Saved / Saving indicator.
                    if b.read_only.is_some() {
                        ui.horizontal(|ui| {
                            theme::icon_widget(ui, Icon::Lock, 15.0, theme::WARN);
                            ui.add(egui::Label::new(
                                RichText::new("Read-only")
                                    .font(theme::font_w(12.5, Weight::Medium))
                                    .color(theme::WARN),
                            ));
                        });
                    } else if b.save_error.is_some() {
                        ui.horizontal(|ui| {
                            theme::icon_widget(ui, Icon::Warning, 15.0, theme::DANGER);
                            ui.add(egui::Label::new(
                                RichText::new("Save failed")
                                    .font(theme::font_w(12.5, Weight::Medium))
                                    .color(theme::DANGER),
                            ));
                        });
                    } else if b.dirty || b.saving {
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(12.0).color(theme::MUTED));
                            ui.add(egui::Label::new(
                                RichText::new("Saving…")
                                    .font(theme::font(12.5))
                                    .color(theme::MUTED),
                            ));
                        });
                    } else {
                        let saved_text = match b.last_saved {
                            Some(when) => {
                                format!("Saved {}", platform::format_clock_local(when))
                            }
                            None => "Saved".to_string(),
                        };
                        ui.horizontal(|ui| {
                            theme::icon_widget(ui, Icon::Check, 15.0, theme::ACCENT);
                            ui.add(egui::Label::new(
                                RichText::new(saved_text)
                                    .font(theme::font(12.5))
                                    .color(theme::MUTED),
                            ));
                        });
                    }
                    ui.add_space(6.0);

                    // Project name (click to rename inline).
                    if let Some(buf) = b.rename_buf.as_mut() {
                        let tid = egui::Id::unique("topbar_rename");
                        let resp = ui.add(
                            egui::TextEdit::singleline(buf)
                                .id(tid)
                                .desired_width(220.0)
                                .char_limit(80)
                                .hint_text("Project name")
                                .margin(Margin::symmetric(8, 5)),
                        );
                        if b.rename_focus {
                            resp.request_focus();
                            b.rename_focus = false;
                        }
                        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                        if esc {
                            rename_cancel = true;
                        } else if enter || resp.lost_focus() {
                            rename_commit = Some(buf.clone());
                        }
                    } else {
                        let name = &b.project.name;
                        let shown: String = if name.chars().count() > 34 {
                            let mut s: String = name.chars().take(32).collect();
                            s.push('…');
                            s
                        } else {
                            name.clone()
                        };
                        let resp = theme::button(ui, Some(Icon::Edit), &shown, BtnKind::Ghost);
                        if b.read_only.is_some() {
                            resp.on_disabled_hover_text("Read-only projects cannot be renamed");
                            let _ = resp;
                        } else {
                            let resp = resp.on_hover_text(
                                "Click to rename the project (Enter to save, Esc to cancel)",
                            );
                            if resp.clicked() {
                                start_rename = true;
                            }
                        }
                    }
                }
                if start_rename {
                    if let Some(b) = self.builder.as_mut() {
                        b.rename_buf = Some(b.project.name.clone());
                        b.rename_focus = true;
                    }
                }
                if rename_cancel {
                    if let Some(b) = self.builder.as_mut() {
                        b.rename_buf = None;
                    }
                }
                if let Some(buf) = rename_commit {
                    self.commit_project_rename(buf);
                }
                if leave {
                    self.leave_builder(ui.ctx());
                }
            });
        });
        // Bottom border of the top bar.
        ui.painter().hline(
            bar_rect.x_range(),
            bar_rect.bottom() - 0.5,
            Stroke::new(1.0, theme::BORDER),
        );
    }

    fn commit_project_rename(&mut self, buf: String) {
        let trimmed = buf.trim();
        let mut error: Option<String> = None;
        if trimmed.is_empty() || trimmed.chars().count() > 60 {
            error = Some("Project names must be 1–60 characters.".to_string());
        }
        if let Some(b) = self.builder.as_mut() {
            b.rename_buf = None;
            if let Some(msg) = error {
                // Reopen with the edit buffer so the user can correct it.
                b.rename_buf = Some(buf);
                b.rename_focus = true;
                self.toast_error(msg, None);
                return;
            }
            let new_name = trimmed.to_string();
            if new_name != b.project.name {
                b.edit(|p| p.name = new_name);
            }
        }
    }
}

impl eframe::App for WatchFaceApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.tick(&ctx);

        if ctx.input(|i| i.viewport().close_requested()) {
            let ok = self.flush_on_close(&ctx);
            if !ok {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }

        egui::Panel::top("app_top_bar")
            .exact_size(56.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::TOPBAR)
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(ui, |ui| {
                self.show_top_bar(ui);
            });

        match self.screen {
            Screen::Library => self.show_library(ui),
            Screen::Builder => self.show_builder(ui),
        }

        self.show_toasts(&ctx);
        self.schedule_repaint(&ctx);
    }
}

/// Layout helper: a horizontal row of evenly-sized painted buttons filling
/// `width`, returning their responses.
pub fn three_buttons(
    ui: &mut Ui,
    width: f32,
    height: f32,
    gap: f32,
    items: [(Option<Icon>, &str, BtnKind, bool); 3],
) -> [egui::Response; 3] {
    let w = ((width - 2.0 * gap) / 3.0).max(40.0);
    let mut out: Vec<egui::Response> = Vec::with_capacity(3);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (icon, text, kind, enabled) in items {
            out.push(theme::button_sized_enabled(
                ui,
                Vec2::new(w, height),
                icon,
                text,
                kind,
                enabled,
            ));
        }
    });
    // Always produce three responses.
    while out.len() < 3 {
        let (_, r) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
        out.push(r);
    }
    [out.remove(0), out.remove(0), out.remove(0)]
}

/// Draw a thin divider line across the current ui at the cursor.
pub fn divider(ui: &mut Ui, top_margin: f32, bottom_margin: f32) {
    ui.add_space(top_margin);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, theme::BORDER),
    );
    ui.add_space(bottom_margin);
}

/// A small rounded label with custom text colour used in dense places.
pub fn small_tag(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    theme::badge(ui, text, fg, bg)
}

/// Paint a subtle segmented-control background.
pub fn segmented_bg(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect(
        rect,
        CornerRadius::same(8),
        theme::INSET,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );
}

/// A child-UI scope placed at an explicit rectangle.
pub fn scope_at<R>(
    ui: &mut Ui,
    rect: egui::Rect,
    layout: Layout,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.scope_builder(UiBuilder::new().max_rect(rect).layout(layout), add)
        .inner
}

/// Shorthand for `Align2::LEFT_CENTER`.
pub const LEFT_CENTER: Align2 = Align2::LEFT_CENTER;
