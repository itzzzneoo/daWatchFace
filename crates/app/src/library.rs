//! Library screen: project cards with cached thumbnails, inline rename,
//! duplicate/delete, the New project dialog, Watch format tab, About tab and
//! recovery for damaged project folders.

use std::collections::HashMap;
use std::path::PathBuf;

use dawatchface_core::format_id::{Consensus, SUPPORTED_CANVAS, StoreParams};
use dawatchface_core::project::Compatibility;
use dawatchface_core::store::ProjectSummary;
use dawatchface_core::{THUMB_H, THUMB_W};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, CornerRadius, CursorIcon, Frame, Id, Key, Layout,
    Margin, Modifiers, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, TextureOptions, Ui, UiBuilder, Vec2,
};

use crate::WatchFaceApp;
use crate::platform;
use crate::state::{
    CachedThumb, CorruptInfo, DeleteTarget, InlineRename, LibraryTab, NewProjectDraft, Screen,
    WatchFormatState,
};
use crate::store_check::{CheckOutcome, CheckRequest, format_bytes};
use crate::theme::{self, BtnKind, Icon, Weight};

const CARD_W: f32 = 204.0;
const CARD_H: f32 = 316.0;
const CARD_GAP: f32 = 16.0;
const CARD_PAD: f32 = 10.0;
const THUMB_H_F: f32 = (CARD_W - 2.0 * CARD_PAD) * (163.0 / 140.0);

/// Resolution options shown in the New project dialog. Only the fixed
/// 240 × 296 layout implemented by this build is offered.
const RESOLUTIONS: &[&str] = &["240 × 296"];

enum LibAction {
    Open(String),
    OpenCorrupt(String),
    StartRename {
        id: String,
        name: String,
    },
    RenameSubmit {
        id: String,
        name: String,
    },
    RenameCancel,
    Duplicate(String),
    Reveal(String),
    AskDelete {
        id: String,
        name: String,
        corrupt: bool,
    },
    NewProject,
    Tab(LibraryTab),
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

fn fit_text(painter: &egui::Painter, text: &str, font: egui::FontId, max_w: f32) -> String {
    let g = painter.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE);
    if g.size().x <= max_w {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let cand: String = chars.iter().collect::<String>() + "…";
        let g = painter.layout_no_wrap(cand.clone(), font.clone(), Color32::WHITE);
        if g.size().x <= max_w {
            return cand;
        }
    }
    "…".to_string()
}

fn text_width(painter: &egui::Painter, text: &str, font: egui::FontId) -> f32 {
    painter
        .layout_no_wrap(text.to_string(), font, Color32::WHITE)
        .size()
        .x
}

fn menu_item(ui: &mut Ui, icon: Icon, label: &str, danger: bool) -> egui::Response {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    let fg = if danger { theme::DANGER } else { theme::TEXT };
    if resp.hovered() {
        let fill = if danger {
            theme::DANGER_SOFT
        } else {
            theme::CARD_HOVER
        };
        ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    theme::paint_icon(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 16.0, rect.center().y),
            Vec2::splat(15.0),
        ),
        icon,
        if danger { theme::DANGER } else { theme::MUTED },
    );
    ui.painter().text(
        Pos2::new(rect.left() + 32.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::font_w(13.0, Weight::Medium),
        fg,
    );
    resp
}

impl WatchFaceApp {
    /// Rescan the projects folder and refresh cached thumbnail textures.
    pub fn refresh_library(&mut self, ctx: &egui::Context) {
        let Some(store) = self.store.as_ref() else {
            self.library.projects.clear();
            self.library.thumbs.clear();
            return;
        };
        let projects = store.list();
        let mut thumbs: HashMap<String, CachedThumb> = HashMap::new();
        let mut old = std::mem::take(&mut self.library.thumbs);
        for p in &projects {
            let Some(rgb) = &p.thumbnail else {
                continue;
            };
            if rgb.len() != (THUMB_W * THUMB_H * 3) as usize {
                continue;
            }
            if let Some(existing) = old.remove(&p.id) {
                if existing.updated_at == p.updated_at {
                    thumbs.insert(p.id.clone(), existing);
                    continue;
                }
            }
            let img = ColorImage::from_rgb([THUMB_W as usize, THUMB_H as usize], rgb);
            let tex = ctx.load_texture(format!("lib_thumb_{}", p.id), img, TextureOptions::LINEAR);
            thumbs.insert(
                p.id.clone(),
                CachedThumb {
                    updated_at: p.updated_at.clone(),
                    tex,
                },
            );
        }
        self.library.thumbs = thumbs;
        self.library.projects = projects;
        // Drop transient UI that pointed at projects which no longer exist.
        if let Some(r) = &self.library.renaming {
            if !self.library.projects.iter().any(|p| p.id == r.id) {
                self.library.renaming = None;
            }
        }
        if let Some(d) = &self.library.delete_target {
            if !self.library.projects.iter().any(|p| p.id == d.id) {
                self.library.delete_target = None;
            }
        }
        if let Some(c) = &self.library.corrupt {
            if !self.library.projects.iter().any(|p| p.id == c.id) {
                self.library.corrupt = None;
            }
        }
    }

    pub fn show_library(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut actions: Vec<LibAction> = Vec::new();

        if self.library.new_project.is_none()
            && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::N))
        {
            actions.push(LibAction::NewProject);
        }

        // Left navigation: Projects / Watch format / About.
        let nav = egui::Panel::left("library_nav")
            .exact_size(200.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                if nav_tab(
                    ui,
                    Icon::Folder,
                    "Projects",
                    self.library.tab == LibraryTab::Projects,
                )
                .clicked()
                {
                    actions.push(LibAction::Tab(LibraryTab::Projects));
                }
                if nav_tab(
                    ui,
                    Icon::Watch,
                    "Watch format",
                    self.library.tab == LibraryTab::WatchFormat,
                )
                .clicked()
                {
                    actions.push(LibAction::Tab(LibraryTab::WatchFormat));
                }
                if nav_tab(
                    ui,
                    Icon::Info,
                    "About",
                    self.library.tab == LibraryTab::About,
                )
                .clicked()
                {
                    actions.push(LibAction::Tab(LibraryTab::About));
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    theme::faint(ui, &format!("Version {}", env!("CARGO_PKG_VERSION")));
                });
            });
        let nav_rect = nav.response.rect;
        ui.painter().vline(
            nav_rect.right() - 0.5,
            nav_rect.y_range(),
            Stroke::new(1.0, theme::BORDER),
        );

        // Main content.
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme::BG)
                    .inner_margin(Margin::symmetric(28, 22)),
            )
            .show(ui, |ui| match self.library.tab {
                LibraryTab::Projects => self.show_projects_tab(ui, &ctx, &mut actions),
                LibraryTab::WatchFormat => self.show_watch_format_tab(ui),
                LibraryTab::About => show_about_tab(ui),
            });

        self.handle_lib_actions(&ctx, actions);

        if self.screen == Screen::Library && self.builder.is_none() {
            self.show_new_project_modal(&ctx);
            self.show_delete_modal(&ctx);
            self.show_corrupt_modal(&ctx);
        }
    }

    fn show_projects_tab(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        actions: &mut Vec<LibAction>,
    ) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                theme::heading(ui, "My projects");
                let n = self.library.projects.len();
                theme::muted(ui, &format!("{n} project{}", if n == 1 { "" } else { "s" }));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::button(ui, Some(Icon::Plus), "New project", BtnKind::Primary)
                    .on_hover_text("Create a new project (Ctrl+N)")
                    .clicked()
                {
                    actions.push(LibAction::NewProject);
                }
            });
        });
        ui.add_space(14.0);

        if let Some(err) = self.startup_error.clone() {
            Frame::new()
                .fill(theme::DANGER_SOFT)
                .stroke(Stroke::new(1.0, theme::DANGER))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        theme::icon_widget(ui, Icon::Warning, 18.0, theme::DANGER);
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "The project folder is not available: {err}"
                                ))
                                .font(theme::font(13.0))
                                .color(theme::TEXT),
                            )
                            .wrap(),
                        );
                    });
                });
            ui.add_space(12.0);
        }

        if self.library.projects.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.5 - 170.0).max(20.0));
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::hover());
                let c = rect.center();
                ui.painter().circle_filled(c, 38.0, theme::ACCENT_SOFT);
                theme::paint_logo(ui.painter(), Rect::from_center_size(c, Vec2::splat(52.0)));
                ui.add_space(14.0);
                theme::heading(ui, "No projects yet.");
                ui.add_space(2.0);
                theme::muted(ui, "Create your first project.");
                ui.add_space(14.0);
                if theme::button(ui, Some(Icon::Plus), "New project", BtnKind::Primary).clicked() {
                    actions.push(LibAction::NewProject);
                }
                ui.add_space(14.0);
                if let Some(store) = &self.store {
                    theme::faint(
                        ui,
                        &format!("Projects are saved in {}", store.projects_dir().display()),
                    );
                }
            });
            return;
        }

        ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let mut renaming = self.library.renaming.take();
                ui.spacing_mut().item_spacing = Vec2::new(CARD_GAP, CARD_GAP);
                ui.horizontal_wrapped(|ui| {
                    for p in &self.library.projects {
                        let thumb = self.library.thumbs.get(&p.id).map(|t| &t.tex);
                        show_card(ui, ctx, p, thumb, &mut renaming, actions);
                    }
                });
                self.library.renaming = renaming;
            });
    }

    fn handle_lib_actions(&mut self, ctx: &egui::Context, actions: Vec<LibAction>) {
        for action in actions {
            match action {
                LibAction::Open(id) => {
                    self.open_project(ctx, &id);
                    return;
                }
                LibAction::OpenCorrupt(id) => {
                    if let Some(p) = self.library.projects.iter().find(|p| p.id == id) {
                        self.library.corrupt = Some(CorruptInfo {
                            id: p.id.clone(),
                            name: p.name.clone(),
                            error: p.error.clone().unwrap_or_else(|| {
                                "The project file could not be read.".to_string()
                            }),
                        });
                    }
                }
                LibAction::StartRename { id, name } => {
                    self.library.renaming = Some(InlineRename {
                        id,
                        buf: name,
                        error: None,
                        focus: true,
                    });
                }
                LibAction::RenameSubmit { id, name } => {
                    let trimmed = name.trim();
                    let invalid = if trimmed.is_empty() || trimmed.chars().count() > 60 {
                        Some("Project names must be 1–60 characters.".to_string())
                    } else {
                        None
                    };
                    if let Some(msg) = invalid {
                        self.library.renaming = Some(InlineRename {
                            id,
                            buf: name,
                            error: Some(msg),
                            focus: true,
                        });
                        continue;
                    }
                    let res = self.store.clone().map(|s| s.rename(&id, trimmed));
                    match res {
                        Some(Ok(p)) => {
                            self.library.renaming = None;
                            self.refresh_library(ctx);
                            self.toast_success(format!("Renamed to “{}”.", p.name));
                        }
                        Some(Err(e)) => {
                            self.library.renaming = Some(InlineRename {
                                id,
                                buf: name,
                                error: Some(format!("Could not rename: {e}")),
                                focus: true,
                            });
                        }
                        None => {
                            self.library.renaming = None;
                        }
                    }
                }
                LibAction::RenameCancel => {
                    self.library.renaming = None;
                }
                LibAction::Duplicate(id) => {
                    let res = self.store.clone().map(|s| s.duplicate(&id));
                    match res {
                        Some(Ok(p)) => {
                            self.refresh_library(ctx);
                            self.toast_success(format!("Duplicated as “{}”.", p.name));
                        }
                        Some(Err(e)) => {
                            self.toast_error(
                                "Could not duplicate the project",
                                Some(e.to_string()),
                            );
                        }
                        None => {}
                    }
                }
                LibAction::Reveal(id) => {
                    if let Some(store) = &self.store {
                        platform::reveal_in_folder(&store.project_dir(&id));
                    }
                }
                LibAction::AskDelete { id, name, corrupt } => {
                    self.library.renaming = None;
                    self.library.delete_target = Some(DeleteTarget { id, name, corrupt });
                }
                LibAction::NewProject => {
                    self.library.new_project = Some(NewProjectDraft {
                        name: "Untitled project".to_string(),
                        focus: true,
                        error: None,
                    });
                }
                LibAction::Tab(tab) => {
                    self.library.tab = tab;
                    self.library.renaming = None;
                }
            }
        }
    }

    // -- New project modal ---------------------------------------------------

    fn create_project_from_draft(&mut self, ctx: &egui::Context, mut draft: NewProjectDraft) {
        let name = draft.name.trim().to_string();
        if name.chars().count() > 60 {
            draft.error = Some("Project names must be 1–60 characters.".to_string());
            draft.focus = true;
            self.library.new_project = Some(draft);
            return;
        }
        let Some(store) = self.store.clone() else {
            draft.error = Some("The project folder is not available.".to_string());
            self.library.new_project = Some(draft);
            return;
        };
        match store.create(&name) {
            Ok(project) => {
                let id = project.id.clone();
                self.library.tab = LibraryTab::Projects;
                self.open_project(ctx, &id);
            }
            Err(e) => {
                draft.error = Some(format!("Could not create the project: {e}"));
                self.library.new_project = Some(draft);
            }
        }
    }

    fn show_new_project_modal(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.library.new_project.take() else {
            return;
        };
        enum Outcome {
            Pending,
            Cancel,
            Create,
        }
        let mut outcome = Outcome::Pending;
        let mr = egui::Modal::new(Id::unique("lib_new_project"))
            .frame(theme::modal_frame())
            .show(ctx, |ui| {
                ui.set_width(500.0);
                theme::heading(ui, "New project");
                ui.add_space(2.0);
                theme::muted(ui, "Name your project and choose a format.");
                ui.add_space(14.0);
                theme::caption(ui, "NAME");
                let name_resp = ui.add(
                    TextEdit::singleline(&mut draft.name)
                        .id(Id::unique("new_project_name"))
                        .desired_width(f32::INFINITY)
                        .char_limit(60)
                        .hint_text("Untitled project")
                        .margin(Margin::symmetric(10, 8)),
                );
                if draft.focus {
                    name_resp.request_focus();
                    draft.focus = false;
                }
                let enter_in_name =
                    name_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.add_space(12.0);
                theme::caption(ui, "WATCH-FACE FORMAT");
                ui.add_space(4.0);
                ScrollArea::vertical()
                    .id_salt("new_project_format_scroll")
                    .max_height(340.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                        type_card(ui, true, "v2 New Format", "0x23", None);
                        type_card_disabled(ui, "Type A", "0x04");
                        type_card_disabled(ui, "Type B", "0x84");
                        type_card_disabled(ui, "Type C", "0x81");
                    });
                ui.add_space(12.0);
                theme::caption(ui, "RESOLUTION");
                ui.add_space(4.0);
                resolution_picker(ui);
                if let Some(err) = &draft.error {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(err)
                                .font(theme::font(12.5))
                                .color(theme::DANGER),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, Some(Icon::Plus), "Create project", BtnKind::Primary)
                            .on_hover_text("Create the project and open it (Enter)")
                            .clicked()
                            || enter_in_name
                        {
                            outcome = Outcome::Create;
                        }
                        if theme::button(ui, None, "Cancel", BtnKind::Secondary)
                            .on_hover_text("Close without creating anything (Esc)")
                            .clicked()
                        {
                            outcome = Outcome::Cancel;
                        }
                    });
                });
            });
        if matches!(outcome, Outcome::Pending) && mr.should_close() {
            outcome = Outcome::Cancel;
        }
        match outcome {
            Outcome::Pending => {
                self.library.new_project = Some(draft);
            }
            Outcome::Cancel => {}
            Outcome::Create => self.create_project_from_draft(ctx, draft),
        }
    }

    // -- Delete confirmation -------------------------------------------------

    fn show_delete_modal(&mut self, ctx: &egui::Context) {
        let Some(target) = self.library.delete_target.take() else {
            return;
        };
        let mut confirm = false;
        let mut cancel = false;
        let mr = egui::Modal::new(Id::unique("lib_delete_project"))
            .frame(theme::modal_frame())
            .show(ctx, |ui| {
                ui.set_width(430.0);
                ui.horizontal(|ui| {
                    theme::icon_widget(ui, Icon::Warning, 22.0, theme::DANGER);
                    theme::subheading(ui, "Delete this project?");
                });
                ui.add_space(8.0);
                let msg = if target.corrupt {
                    format!(
                        "Delete the damaged project folder “{}”? Its folder and assets will be removed.",
                        target.name
                    )
                } else {
                    format!(
                        "Delete “{}”? Its folder and assets will be removed.",
                        target.name
                    )
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(msg)
                            .font(theme::font_w(13.5, Weight::Medium))
                            .color(theme::TEXT),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                theme::muted(ui, "This cannot be undone.");
                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::button(ui, Some(Icon::Trash), "Delete project", BtnKind::Danger).clicked() {
                        confirm = true;
                    }
                    if theme::button(ui, None, "Cancel", BtnKind::Secondary).clicked() {
                        cancel = true;
                    }
                });
                if !cancel && !confirm && ui.input(|i| i.key_pressed(Key::Enter)) {
                    confirm = true;
                }
            });
        if !confirm && !cancel && mr.should_close() {
            cancel = true;
        }
        if confirm {
            let Some(store) = self.store.clone() else {
                return;
            };
            match store.delete(&target.id) {
                Ok(()) => {
                    self.refresh_library(ctx);
                    self.toast_success(format!("Deleted “{}”.", target.name));
                }
                Err(e) => {
                    self.toast_error("Could not delete the project", Some(e.to_string()));
                }
            }
        } else if !cancel {
            self.library.delete_target = Some(target);
        }
    }

    // -- Corrupt project recovery --------------------------------------------

    fn show_corrupt_modal(&mut self, ctx: &egui::Context) {
        let Some(info) = self.library.corrupt.clone() else {
            return;
        };
        enum Outcome {
            Pending,
            Close,
            Reveal,
            Delete,
        }
        let mut outcome = Outcome::Pending;
        let mr = egui::Modal::new(Id::unique("lib_corrupt_project"))
            .frame(theme::modal_frame())
            .show(ctx, |ui| {
                ui.set_width(500.0);
                ui.horizontal(|ui| {
                    theme::icon_widget(ui, Icon::Warning, 22.0, theme::WARN);
                    theme::subheading(ui, "This project could not be opened");
                });
                ui.add_space(8.0);
                theme::muted(ui, &format!("Project folder: {}", info.id));
                ui.add_space(8.0);
                Frame::new()
                    .fill(theme::INSET)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&info.error)
                                    .font(theme::font(12.5))
                                    .color(theme::DANGER),
                            )
                            .wrap(),
                        );
                    });
                ui.add_space(8.0);
                theme::note(
                    ui,
                    "Nothing was changed or removed. You can inspect the folder, repair project.json by hand, or delete the damaged project.",
                );
                ui.add_space(14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::button(ui, Some(Icon::Trash), "Delete project…", BtnKind::Danger).clicked() {
                        outcome = Outcome::Delete;
                    }
                    if theme::button(ui, Some(Icon::Folder), "Show folder", BtnKind::Secondary).clicked() {
                        outcome = Outcome::Reveal;
                    }
                    if theme::button(ui, None, "Close", BtnKind::Secondary).clicked() {
                        outcome = Outcome::Close;
                    }
                });
            });
        if matches!(outcome, Outcome::Pending) && mr.should_close() {
            outcome = Outcome::Close;
        }
        match outcome {
            Outcome::Pending => {}
            Outcome::Close => {
                self.library.corrupt = None;
            }
            Outcome::Reveal => {
                if let Some(store) = &self.store {
                    platform::reveal_in_folder(&store.project_dir(&info.id));
                }
                self.library.corrupt = Some(info);
            }
            Outcome::Delete => {
                self.library.corrupt = None;
                self.library.delete_target = Some(DeleteTarget {
                    id: info.id,
                    name: info.name,
                    corrupt: true,
                });
            }
        }
    }

    fn show_watch_format_tab(&mut self, ui: &mut Ui) {
        let mut start: Option<(u64, StoreParams)> = None;
        let mut reveal: Option<PathBuf> = None;
        {
            let wf = &mut self.library.watch_format;
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width().min(900.0), 0.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            watch_format_content(ui, wf, &mut start, &mut reveal);
                        },
                    );
                });
        }
        if let Some((generation, params)) = start {
            self.store_check_worker
                .submit(CheckRequest { generation, params });
        }
        if let Some(path) = reveal {
            platform::reveal_in_folder(&path);
        }
    }
}

/// Sidebar tab row for the Library navigation.
fn nav_tab(ui: &mut Ui, icon: Icon, label: &str, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(8), theme::ACCENT_SOFT);
        let bar = Rect::from_min_size(
            Pos2::new(rect.left(), rect.top() + 8.0),
            Vec2::new(3.0, rect.height() - 16.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(8), theme::CARD);
    }
    let fg = if selected {
        theme::ACCENT
    } else if resp.hovered() {
        theme::TEXT
    } else {
        theme::MUTED
    };
    theme::paint_icon(
        painter,
        Rect::from_center_size(
            Pos2::new(rect.left() + 24.0, rect.center().y),
            Vec2::splat(17.0),
        ),
        icon,
        fg,
    );
    painter.text(
        Pos2::new(rect.left() + 42.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::font_w(
            14.0,
            if selected {
                Weight::Medium
            } else {
                Weight::Regular
            },
        ),
        fg,
    );
    if resp.has_focus() {
        painter.rect_stroke(
            rect.expand(1.0),
            CornerRadius::same(9),
            Stroke::new(1.5, theme::ACCENT),
            StrokeKind::Outside,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Watch format tab: store inputs, the download/check trigger and results.
fn watch_format_content(
    ui: &mut Ui,
    wf: &mut WatchFormatState,
    start: &mut Option<(u64, StoreParams)>,
    reveal: &mut Option<PathBuf>,
) {
    theme::heading(ui, "Watch format");
    ui.add_space(4.0);
    theme::note(
        ui,
        "Enter the watch values from daWatch → About → watch info. daWatchFace downloads 5 random watch faces for your watch from the MoYoung store into a temporary folder, checks each file and reports the detected format and whether this app can build it.",
    );
    ui.add_space(14.0);

    egui::Frame::new()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::subheading(ui, "Watch values from daWatch");
            ui.add_space(12.0);

            let field_w = ((ui.available_width() - 20.0) / 2.0).clamp(180.0, 420.0);
            let editable = !wf.running;
            egui::Grid::new("watch_format_inputs")
                .num_columns(2)
                .spacing(Vec2::new(20.0, 10.0))
                .show(ui, |ui| {
                    param_field(
                        ui,
                        "Face templates (tpls)",
                        &mut wf.inputs.tpls,
                        field_w,
                        editable,
                    );
                    param_field(
                        ui,
                        "Firmware version (fv)",
                        &mut wf.inputs.fv,
                        field_w,
                        editable,
                    );
                    ui.end_row();
                    param_field(
                        ui,
                        "Store API version (api_ver)",
                        &mut wf.inputs.api_ver,
                        field_w,
                        editable,
                    );
                    param_field(
                        ui,
                        "Feature version (func_ver)",
                        &mut wf.inputs.func_ver,
                        field_w,
                        editable,
                    );
                    ui.end_row();
                    param_field(
                        ui,
                        "Max face size in bytes (max_size)",
                        &mut wf.inputs.max_size,
                        field_w,
                        editable,
                    );
                    ui.end_row();
                });

            if let Some(err) = &wf.input_error {
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(err)
                            .font(theme::font_w(12.5, Weight::Medium))
                            .color(theme::DANGER),
                    )
                    .wrap(),
                );
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let label = if wf.running {
                    "Checking…"
                } else {
                    "Download 5 faces & check"
                };
                if theme::button_sized_enabled(
                    ui,
                    Vec2::new(250.0, 34.0),
                    Some(Icon::Watch),
                    label,
                    BtnKind::Primary,
                    !wf.running,
                )
                .clicked()
                {
                    match wf.inputs.validate() {
                        Ok(()) => {
                            wf.input_error = None;
                            wf.result = None;
                            wf.running = true;
                            wf.generation = wf.generation.wrapping_add(1);
                            wf.progress = "Starting…".to_string();
                            *start = Some((wf.generation, wf.inputs.clone()));
                        }
                        Err(err) => wf.input_error = Some(err),
                    }
                }
                if wf.running {
                    ui.add(egui::Spinner::new().size(14.0).color(theme::MUTED));
                    ui.add(
                        egui::Label::new(
                            RichText::new(&wf.progress)
                                .font(theme::font(12.5))
                                .color(theme::MUTED),
                        )
                        .wrap(),
                    );
                }
            });
        });

    if let Some(outcome) = &wf.result {
        ui.add_space(16.0);
        watch_format_result(ui, outcome, reveal);
    }
}

fn param_field(ui: &mut Ui, label: &str, value: &mut String, width: f32, enabled: bool) {
    ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::LEFT), |ui| {
        ui.set_width(width);
        theme::caption(ui, label);
        ui.add_space(2.0);
        ui.add_enabled(
            enabled,
            TextEdit::singleline(value)
                .id(Id::unique(("watch_format", label)))
                .desired_width(width)
                .char_limit(120)
                .margin(Margin::symmetric(10, 8)),
        );
    });
}

fn watch_format_result(ui: &mut Ui, outcome: &CheckOutcome, reveal: &mut Option<PathBuf>) {
    match outcome {
        CheckOutcome::Failed { error } => {
            result_banner(
                ui,
                Icon::Warning,
                theme::DANGER,
                theme::DANGER_SOFT,
                "Could not check the store",
                error,
            );
        }
        CheckOutcome::Finished {
            folder,
            pool_size,
            samples,
            failures,
            consensus,
        } => {
            match consensus {
                Consensus::Empty => {
                    let detail = if failures.is_empty() {
                        "No watch faces were returned for these values.".to_string()
                    } else {
                        "None of the selected watch faces could be downloaded. See the errors below."
                            .to_string()
                    };
                    result_banner(
                        ui,
                        Icon::Warning,
                        theme::DANGER,
                        theme::DANGER_SOFT,
                        "No faces to check",
                        &detail,
                    );
                }
                Consensus::Agree {
                    format,
                    canvas,
                    supported,
                    reason,
                    size_mismatches,
                } => {
                    let n = samples.len();
                    let face_noun = if n == 1 { "face" } else { "faces" };
                    let canvas_text = canvas
                        .map(|c| format!(" at {}", c.label()))
                        .unwrap_or_default();
                    if *supported {
                        let mut detail = format!(
                            "All {n} downloaded {face_noun} use {}{canvas_text}. daWatchFace builds {} only, so this watch's format is supported.",
                            format.label(),
                            SUPPORTED_CANVAS.label()
                        );
                        if *size_mismatches > 0 {
                            detail.push_str(&format!(
                                " Note: {size_mismatches} file(s) did not match the size listed by the store."
                            ));
                        }
                        if !failures.is_empty() {
                            detail.push_str(&format!(
                                " {} selected face(s) could not be downloaded and were skipped.",
                                failures.len()
                            ));
                        }
                        result_banner(
                            ui,
                            Icon::Check,
                            theme::ACCENT,
                            theme::ACCENT_SOFT,
                            "Supported by daWatchFace",
                            &detail,
                        );
                    } else {
                        let reason_text = reason.clone().unwrap_or_else(|| {
                            format!("{} is not supported by daWatchFace.", format.label())
                        });
                        let mut detail =
                            format!("All {n} downloaded {face_noun} agree: {reason_text}");
                        if *size_mismatches > 0 {
                            detail.push_str(&format!(
                                " Note: {size_mismatches} file(s) did not match the size listed by the store."
                            ));
                        }
                        if !failures.is_empty() {
                            detail.push_str(&format!(
                                " {} selected face(s) could not be downloaded and were skipped.",
                                failures.len()
                            ));
                        }
                        result_banner(
                            ui,
                            Icon::Warning,
                            theme::WARN,
                            theme::WARN_SOFT,
                            "Not supported by daWatchFace",
                            &detail,
                        );
                    }
                }
                Consensus::Disagree {
                    groups,
                    size_mismatches,
                } => {
                    let listed = groups
                        .iter()
                        .map(|g| g.describe())
                        .collect::<Vec<_>>()
                        .join("; ");
                    let mut detail = format!(
                        "The downloaded faces do not all use the same format ({listed}). daWatchFace needs a consistent format to report whether it is supported."
                    );
                    if *size_mismatches > 0 {
                        detail.push_str(&format!(
                            " Note: {size_mismatches} file(s) did not match the size listed by the store."
                        ));
                    }
                    if !failures.is_empty() {
                        detail.push_str(&format!(
                            " {} selected face(s) could not be downloaded and were skipped.",
                            failures.len()
                        ));
                    }
                    result_banner(
                        ui,
                        Icon::Warning,
                        theme::WARN,
                        theme::WARN_SOFT,
                        "Faces do not agree",
                        &detail,
                    );
                }
            }

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                let _ = theme::icon_widget(ui, Icon::Folder, 15.0, theme::MUTED);
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{pool_size} face(s) in the store · saved to {}",
                            folder.display()
                        ))
                        .font(theme::font(12.5))
                        .color(theme::MUTED),
                    )
                    .wrap(),
                );
            });
            ui.add_space(6.0);
            if theme::button(ui, Some(Icon::Folder), "Show in folder", BtnKind::Secondary).clicked()
            {
                *reveal = Some(folder.clone());
            }

            if !samples.is_empty() {
                ui.add_space(14.0);
                theme::caption(ui, &format!("Downloaded faces ({})", samples.len()));
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (index, sample) in samples.iter().enumerate() {
                            if index > 0 {
                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(8.0);
                            }
                            sample_row(ui, sample);
                        }
                    });
            }

            if !failures.is_empty() {
                ui.add_space(14.0);
                theme::caption(ui, &format!("Could not download ({})", failures.len()));
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (index, failure) in failures.iter().enumerate() {
                            if index > 0 {
                                ui.add_space(6.0);
                            }
                            let name = failure.name.trim();
                            let who = if name.is_empty() {
                                format!("Face #{}", failure.id)
                            } else {
                                format!("{name} (#{})", failure.id)
                            };
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{who}: {}", failure.error))
                                        .font(theme::font(12.0))
                                        .color(theme::DANGER),
                                )
                                .wrap(),
                            );
                        }
                    });
            }
        }
    }
}

fn result_banner(ui: &mut Ui, icon: Icon, fg: Color32, bg: Color32, title: &str, detail: &str) {
    let border = Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 90);
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                theme::paint_icon(ui.painter(), icon_rect, icon, fg);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .font(theme::font_w(16.0, Weight::Bold))
                                .color(fg),
                        )
                        .wrap(),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(detail)
                                .font(theme::font(13.0))
                                .color(theme::TEXT),
                        )
                        .wrap(),
                    );
                });
            });
        });
}

fn sample_row(ui: &mut Ui, sample: &dawatchface_core::format_id::SampleObservation) {
    let detected = &sample.detected;
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::Label::new(
            RichText::new(&sample.file_name)
                .font(theme::font_w(13.0, Weight::Medium))
                .color(theme::TEXT),
        ));
        if detected.is_supported() {
            let _ = theme::badge(ui, "Supported", theme::ACCENT, theme::ACCENT_SOFT);
        } else if !detected.anomalies.is_empty() {
            let _ = theme::badge(ui, "Malformed", theme::DANGER, theme::DANGER_SOFT);
        } else {
            let _ = theme::badge(ui, "Not supported", theme::WARN, theme::WARN_SOFT);
        }
    });
    let name = if sample.name.trim().is_empty() {
        "(no name)"
    } else {
        sample.name.trim()
    };
    let canvas = detected
        .canvas
        .map(|c| c.label())
        .unwrap_or_else(|| "unknown".to_string());
    let size_text = match sample.listed_size {
        Some(listed) if listed == sample.actual_size => {
            format!("{} (matches listed size)", format_bytes(sample.actual_size))
        }
        Some(listed) => format!(
            "{} (store listed {})",
            format_bytes(sample.actual_size),
            format_bytes(listed)
        ),
        None => format_bytes(sample.actual_size),
    };
    ui.add(
        egui::Label::new(
            RichText::new(format!(
                "ID {} · {name} · magic {} · {} · canvas {canvas} · {size_text}",
                sample.id,
                detected.magic_hex(),
                detected.format.label()
            ))
            .font(theme::font(12.0))
            .color(theme::MUTED),
        )
        .wrap(),
    );
    if let Some(reason) = detected.unsupported_reason() {
        ui.add(
            egui::Label::new(
                RichText::new(reason)
                    .font(theme::font(12.0))
                    .color(theme::FAINT),
            )
            .wrap(),
        );
    }
}

/// The About tab: app mark, name, version, description and credit, centred
/// vertically and horizontally in the Library content area.
fn show_about_tab(ui: &mut Ui) {
    const DESCRIPTION: &str = "daWatchFace is a visual watch face builder for watches that connect to the Da Fit app and use the Da Fit/MoYoung watch face format.";
    const CONTENT_HEIGHT: f32 = 310.0;
    let avail = ui.available_size();
    let desc_w = (avail.x - 48.0).clamp(220.0, 560.0);

    ui.vertical_centered(|ui| {
        ui.add_space(((avail.y - CONTENT_HEIGHT) * 0.5).max(10.0));

        let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(132.0), Sense::hover());
        theme::paint_logo(ui.painter(), logo_rect);

        ui.add_space(18.0);
        ui.add(egui::Label::new(
            RichText::new("daWatchFace")
                .font(theme::font_w(32.0, Weight::Bold))
                .color(theme::TEXT),
        ));
        ui.add_space(4.0);
        ui.add(egui::Label::new(
            RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION")))
                .font(theme::font_w(13.5, Weight::Medium))
                .color(theme::MUTED),
        ));
        ui.add_space(20.0);
        ui.allocate_ui_with_layout(
            Vec2::new(desc_w, 0.0),
            Layout::top_down(Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(DESCRIPTION)
                            .font(theme::font(15.0))
                            .color(theme::MUTED),
                    )
                    .wrap(),
                );
            },
        );
        ui.add_space(14.0);
        ui.add(egui::Label::new(
            RichText::new("made by ItzzzNeoo")
                .font(theme::font_w(13.5, Weight::Medium))
                .color(theme::MUTED),
        ));
    });
}

/// Resolution dropdown for the New project dialog. Only the supported
/// 240 × 296 layout is listed.
fn resolution_picker(ui: &mut Ui) {
    let selected = RESOLUTIONS[0];
    let width = ui.available_width();
    egui::ComboBox::from_id_salt("new_project_resolution")
        .width(width)
        .selected_text(
            RichText::new(selected)
                .font(theme::font_w(13.5, Weight::Medium))
                .color(theme::TEXT),
        )
        .show_ui(ui, |ui| {
            ui.set_min_width((width - 18.0).max(220.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            for label in RESOLUTIONS {
                if ui
                    .add(egui::Button::selectable(*label == selected, *label))
                    .clicked()
                {
                    ui.close();
                }
            }
        });
}

/// A visibly disabled watch-type card. It looks like the enabled card but is
/// greyed out and cannot be selected.
fn type_card_disabled(ui: &mut Ui, title: &str, subtitle: &str) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(10),
        theme::INSET,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );
    // Disabled radio mark.
    let c = Pos2::new(rect.left() + 24.0, rect.center().y);
    painter.circle_stroke(c, 8.0, Stroke::new(1.5, theme::BORDER_STRONG));
    // Icon tile.
    let tile = Rect::from_min_size(
        Pos2::new(rect.left() + 44.0, rect.center().y - 16.0),
        Vec2::splat(32.0),
    );
    painter.rect_filled(tile, CornerRadius::same(8), theme::CARD);
    theme::paint_icon(
        painter,
        Rect::from_center_size(tile.center(), Vec2::splat(15.0)),
        Icon::Lock,
        theme::FAINT,
    );
    let btext = "Not supported yet";
    let bw = text_width(painter, btext, theme::font_w(11.0, Weight::Medium)) + 16.0;
    let br = Rect::from_min_size(
        Pos2::new(rect.right() - 14.0 - bw, rect.center().y - 10.0),
        Vec2::new(bw, 20.0),
    );
    theme::paint_badge(painter, br, btext, theme::MUTED, theme::CARD);
    let text_x = tile.right() + 12.0;
    let max_w = (br.left() - 8.0 - text_x).max(40.0);
    let title_font = theme::font_w(14.0, Weight::Medium);
    painter.text(
        Pos2::new(text_x, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        fit_text(painter, title, title_font.clone(), max_w),
        title_font,
        theme::FAINT,
    );
    let sub_font = theme::font(11.5);
    painter.text(
        Pos2::new(text_x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        fit_text(painter, subtitle, sub_font.clone(), max_w),
        sub_font,
        theme::FAINT,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
    }
    resp.on_hover_text("Not supported yet")
}

/// An enabled/selected watch-type card in the New project dialog.
fn type_card(
    ui: &mut Ui,
    selected: bool,
    title: &str,
    subtitle: &str,
    badge: Option<(&str, Color32, Color32)>,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::click());
    let painter = ui.painter();
    let fill = if selected {
        theme::ACCENT_SOFT
    } else if resp.hovered() {
        theme::CARD_HOVER
    } else {
        theme::CARD
    };
    let stroke_col = if selected {
        theme::ACCENT
    } else if resp.hovered() {
        theme::BORDER_STRONG
    } else {
        theme::BORDER
    };
    painter.rect(
        rect,
        CornerRadius::same(10),
        fill,
        Stroke::new(if selected { 1.5 } else { 1.0 }, stroke_col),
        StrokeKind::Inside,
    );
    // Radio mark.
    let c = Pos2::new(rect.left() + 24.0, rect.center().y);
    if selected {
        painter.circle_filled(c, 8.0, theme::ACCENT);
        theme::paint_icon(
            painter,
            Rect::from_center_size(c, Vec2::splat(12.0)),
            Icon::Check,
            theme::ACCENT_TEXT,
        );
    } else {
        painter.circle_stroke(c, 8.0, Stroke::new(1.5, theme::BORDER_STRONG));
    }
    // Neutral watch icon tile (never the app logo).
    let tile = Rect::from_min_size(
        Pos2::new(rect.left() + 44.0, rect.center().y - 16.0),
        Vec2::splat(32.0),
    );
    painter.rect_filled(
        tile,
        CornerRadius::same(8),
        if selected { theme::CARD } else { theme::INSET },
    );
    theme::paint_icon(
        painter,
        Rect::from_center_size(tile.center(), Vec2::splat(18.0)),
        Icon::Watch,
        if selected {
            theme::ACCENT
        } else {
            theme::MUTED
        },
    );
    let mut text_right = rect.right() - 14.0;
    if let Some((btext, bfg, bbg)) = badge {
        let bw = text_width(painter, btext, theme::font_w(11.0, Weight::Medium)) + 16.0;
        let br = Rect::from_min_size(
            Pos2::new(rect.right() - 14.0 - bw, rect.center().y - 10.0),
            Vec2::new(bw, 20.0),
        );
        theme::paint_badge(painter, br, btext, bfg, bbg);
        text_right = br.left() - 8.0;
    }
    let text_x = tile.right() + 12.0;
    let max_w = (text_right - text_x).max(40.0);
    let title_font = theme::font_w(14.0, Weight::Medium);
    painter.text(
        Pos2::new(text_x, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        fit_text(painter, title, title_font.clone(), max_w),
        title_font,
        theme::TEXT,
    );
    let sub_font = theme::font(11.5);
    painter.text(
        Pos2::new(text_x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        fit_text(painter, subtitle, sub_font.clone(), max_w),
        sub_font,
        theme::MUTED,
    );
    if resp.has_focus() {
        painter.rect_stroke(
            rect.expand(1.0),
            CornerRadius::same(11),
            Stroke::new(1.5, theme::ACCENT),
            StrokeKind::Outside,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn show_card(
    ui: &mut Ui,
    ctx: &egui::Context,
    p: &ProjectSummary,
    thumb: Option<&TextureHandle>,
    renaming: &mut Option<InlineRename>,
    actions: &mut Vec<LibAction>,
) {
    let (card_rect, resp) = ui.allocate_exact_size(Vec2::new(CARD_W, CARD_H), Sense::click());
    let hovered = resp.hovered();
    let hover_t = ctx.animate_bool(Id::unique(("lib_card_hover", &p.id)), hovered);
    let lifted = card_rect.translate(Vec2::new(0.0, -2.0 * hover_t));
    let painter = ui.painter().with_clip_rect(ui.clip_rect().expand(6.0));

    // Soft shadow under the lifted card.
    if hover_t > 0.01 {
        let shadow_rect = lifted.translate(Vec2::new(0.0, 3.0 + 5.0 * hover_t));
        painter.rect_filled(
            shadow_rect,
            CornerRadius::same(14),
            Color32::from_black_alpha((34.0 * hover_t) as u8),
        );
    }
    let fill = lerp_color(theme::CARD, theme::CARD_HOVER, hover_t);
    let border = if resp.has_focus() {
        theme::ACCENT
    } else {
        lerp_color(theme::BORDER, theme::BORDER_STRONG, hover_t)
    };
    painter.rect(
        lifted,
        CornerRadius::same(14),
        fill,
        Stroke::new(if resp.has_focus() { 1.5 } else { 1.0 }, border),
        StrokeKind::Inside,
    );

    let inner_l = lifted.left() + CARD_PAD;
    let inner_w = CARD_W - 2.0 * CARD_PAD;
    let thumb_rect = Rect::from_min_size(
        Pos2::new(inner_l, lifted.top() + CARD_PAD),
        Vec2::new(inner_w, THUMB_H_F),
    );
    painter.rect(
        thumb_rect,
        CornerRadius::same(8),
        theme::INSET,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );
    match thumb {
        Some(tex) => {
            let img_rect = thumb_rect.shrink(1.0);
            painter.image(
                tex.id(),
                img_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            let c = thumb_rect.center();
            if p.error.is_some() {
                painter.circle_filled(c, 30.0, theme::CARD_HOVER);
                theme::paint_icon(
                    &painter,
                    Rect::from_center_size(c, Vec2::splat(28.0)),
                    Icon::Warning,
                    theme::FAINT,
                );
            } else {
                theme::paint_logo(&painter, Rect::from_center_size(c, Vec2::splat(48.0)));
            }
            painter.text(
                Pos2::new(c.x, thumb_rect.bottom() - 16.0),
                Align2::CENTER_CENTER,
                if p.error.is_some() {
                    "No preview"
                } else {
                    "Empty project"
                },
                theme::font(11.0),
                theme::FAINT,
            );
        }
    }
    if p.error.is_some() {
        let bw = text_width(&painter, "Damaged", theme::font_w(11.0, Weight::Medium)) + 16.0;
        let br = Rect::from_min_size(
            Pos2::new(thumb_rect.left() + 8.0, thumb_rect.top() + 8.0),
            Vec2::new(bw, 22.0),
        );
        theme::paint_badge(&painter, br, "Damaged", theme::DANGER, theme::DANGER_SOFT);
    }

    let name_y = thumb_rect.bottom() + 14.0;
    let date_y = thumb_rect.bottom() + 32.0;
    let mut is_renaming = false;

    if let Some(r) = renaming.as_mut() {
        if r.id == p.id {
            is_renaming = true;
            let field_rect = Rect::from_min_size(
                Pos2::new(inner_l, thumb_rect.bottom() + 7.0),
                Vec2::new(inner_w, 28.0),
            );
            let te_resp = ui
                .scope_builder(
                    UiBuilder::new()
                        .max_rect(field_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.add(
                            TextEdit::singleline(&mut r.buf)
                                .id(Id::unique(("card_rename", &p.id)))
                                .desired_width(inner_w)
                                .char_limit(60)
                                .margin(Margin::symmetric(6, 4))
                                .hint_text("Project name"),
                        )
                    },
                )
                .inner;
            if r.focus {
                te_resp.request_focus();
                r.focus = false;
            }
            let enter = ui.input(|i| i.key_pressed(Key::Enter));
            let esc = ui.input(|i| i.key_pressed(Key::Escape));
            if esc {
                actions.push(LibAction::RenameCancel);
            } else if enter || te_resp.lost_focus() {
                actions.push(LibAction::RenameSubmit {
                    id: p.id.clone(),
                    name: r.buf.clone(),
                });
            }
            let hint_font = theme::font(11.0);
            if let Some(err) = &r.error {
                painter.text(
                    Pos2::new(inner_l, field_rect.bottom() + 15.0),
                    Align2::LEFT_CENTER,
                    fit_text(&painter, err, hint_font.clone(), inner_w),
                    hint_font,
                    theme::DANGER,
                );
            } else {
                painter.text(
                    Pos2::new(inner_l, field_rect.bottom() + 15.0),
                    Align2::LEFT_CENTER,
                    "Enter to save · Esc to cancel",
                    hint_font,
                    theme::MUTED,
                );
            }
        }
    }

    if !is_renaming {
        let name_font = theme::font_w(14.0, Weight::Medium);
        painter.text(
            Pos2::new(inner_l, name_y),
            Align2::LEFT_CENTER,
            fit_text(&painter, &p.name, name_font.clone(), inner_w),
            name_font,
            theme::TEXT,
        );
        let date_font = theme::font(11.5);
        let date_text = if p.error.is_some() {
            "Folder needs attention".to_string()
        } else if p.updated_at.is_empty() {
            "No date".to_string()
        } else {
            platform::format_updated_local(&p.updated_at)
        };
        painter.text(
            Pos2::new(inner_l, date_y),
            Align2::LEFT_CENTER,
            fit_text(&painter, &date_text, date_font.clone(), inner_w),
            date_font,
            theme::MUTED,
        );
    }

    // Bottom row: status badge (only for exceptional states) + element count
    // + overflow button.
    let row_y = lifted.bottom() - 22.0;
    let badge = if p.error.is_some() {
        Some(("Damaged", theme::DANGER, theme::DANGER_SOFT))
    } else {
        match &p.compatibility {
            Compatibility::Supported => None,
            Compatibility::ReadOnly(_) => Some(("Read-only", theme::WARN, theme::WARN_SOFT)),
        }
    };
    let badge_font = theme::font_w(11.0, Weight::Medium);
    let mut count_left = inner_l;
    if let Some((badge_text, badge_fg, badge_bg)) = badge {
        let bw = text_width(&painter, badge_text, badge_font) + 16.0;
        let badge_rect = Rect::from_min_size(Pos2::new(inner_l, row_y - 10.0), Vec2::new(bw, 20.0));
        theme::paint_badge(&painter, badge_rect, badge_text, badge_fg, badge_bg);
        count_left = badge_rect.right() + 6.0;
    }

    let overflow_rect = Rect::from_min_size(
        Pos2::new(lifted.right() - CARD_PAD - 26.0, row_y - 13.0),
        Vec2::splat(26.0),
    );
    if p.error.is_none() && p.element_count > 0 {
        let cnt_font = theme::font(11.5);
        let cnt_text = format!(
            "{} element{}",
            p.element_count,
            if p.element_count == 1 { "" } else { "s" }
        );
        let max_w = (overflow_rect.left() - 6.0 - count_left).max(0.0);
        if max_w > 20.0 {
            let fitted = fit_text(&painter, &cnt_text, cnt_font.clone(), max_w);
            let w = text_width(&painter, &fitted, cnt_font.clone());
            painter.text(
                Pos2::new(overflow_rect.left() - 6.0 - w, row_y),
                Align2::LEFT_CENTER,
                fitted,
                cnt_font,
                theme::MUTED,
            );
        }
    }

    // Overflow button (added after the card so it wins hit-testing).
    let dots_resp = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(overflow_rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| theme::icon_button(ui, Icon::Dots, 26.0, "More actions"),
        )
        .inner;
    let corrupt = p.error.is_some();
    let pid = p.id.clone();
    let pname = p.name.clone();
    egui::Popup::menu(&dots_resp).show(|ui| {
        ui.set_min_width(200.0);
        if menu_item(ui, Icon::Edit, "Open", false).clicked() {
            if corrupt {
                actions.push(LibAction::OpenCorrupt(pid.clone()));
            } else {
                actions.push(LibAction::Open(pid.clone()));
            }
        }
        if !corrupt {
            if menu_item(ui, Icon::Type, "Rename", false).clicked() {
                actions.push(LibAction::StartRename {
                    id: pid.clone(),
                    name: pname.clone(),
                });
            }
            if menu_item(ui, Icon::Copy, "Duplicate", false).clicked() {
                actions.push(LibAction::Duplicate(pid.clone()));
            }
        }
        if menu_item(ui, Icon::Folder, "Show in folder", false).clicked() {
            actions.push(LibAction::Reveal(pid.clone()));
        }
        ui.separator();
        if menu_item(ui, Icon::Trash, "Delete", true).clicked() {
            actions.push(LibAction::AskDelete {
                id: pid.clone(),
                name: pname.clone(),
                corrupt,
            });
        }
    });

    // Card activation.
    let click_pos_ok = resp
        .interact_pointer_pos()
        .map(|pos| !overflow_rect.contains(pos))
        .unwrap_or(true);
    let open_card = (resp.clicked() && click_pos_ok)
        || (resp.has_focus()
            && !is_renaming
            && ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)));
    if open_card {
        if corrupt {
            actions.push(LibAction::OpenCorrupt(pid));
        } else {
            actions.push(LibAction::Open(pid));
        }
    }
    if hovered && !is_renaming {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
}
