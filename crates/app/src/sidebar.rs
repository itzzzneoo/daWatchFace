//! Builder left sidebar: the pinned Export / Render / Upload action bar and
//! the three collapsible sections (Background, Elements, Fonts).
//!
//! Sections are drawn by plain functions over `&mut BuilderState`. Anything
//! that opens a native dialog or needs the whole app (background / font
//! imports, Auto-fit) is recorded in [`SideEffects`] and applied by
//! [`WatchFaceApp::show_sidebar`] once the builder borrow has ended.

use dawatchface_core::background::{FitMode, cover_crop};
use dawatchface_core::pixel::Rgb565;
use dawatchface_core::project::{
    Element, MAX_BLUR, MAX_DARKEN, MAX_FONT_SIZE, MIN_FONT_SIZE, Project, TimeLayout,
};
use dawatchface_core::text::{FontInfo, FontStore, rasterise_digits};
use dawatchface_core::{CANVAS_H, CANVAS_W};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, ComboBox, CornerRadius, CursorIcon, DragValue, Id,
    Key, Label, Layout, Margin, Pos2, Rect, Response, RichText, ScrollArea, Sense, Slider, Stroke,
    StrokeKind, TextEdit, TextureHandle, TextureOptions, Ui, Vec2,
};

use crate::WatchFaceApp;
use crate::platform;
use crate::state::{ActionKind, BuilderState, HexEdit};
use crate::theme::{self, BtnKind, Icon, Weight};

const PAD_X: i8 = 12;

/// Deferred operations that need the whole app (and possibly native dialogs).
#[derive(Default)]
struct SideEffects {
    import_background: bool,
    remove_background: bool,
    auto_fit: bool,
    import_font: bool,
    remove_font: Option<String>,
    set_face_font: Option<String>,
}

impl WatchFaceApp {
    /// Draw the Builder sidebar and return a pending action-bar click.
    pub fn show_sidebar(&mut self, ui: &mut egui::Ui) -> Option<ActionKind> {
        let ctx = ui.ctx().clone();
        let mut pending: Option<ActionKind> = None;
        let mut fx = SideEffects::default();

        // -- pinned action bar at the bottom ---------------------------------
        egui::Panel::bottom("builder_action_bar")
            .exact_size(66.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(Margin {
                        left: PAD_X,
                        right: PAD_X,
                        top: 0,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                crate::divider(ui, 0.0, 0.0);
                ui.add_space(12.0);
                let w = ui.available_width();
                let [export, render, upload] = crate::three_buttons(
                    ui,
                    w,
                    40.0,
                    8.0,
                    [
                        (Some(Icon::Export), "Export", BtnKind::Secondary, true),
                        (Some(Icon::Render), "Render", BtnKind::Secondary, true),
                        (Some(Icon::Upload), "Upload", BtnKind::Primary, false),
                    ],
                );
                let export = export.on_hover_text(
                    "Export the watch-face pack (.bin)  ·  Ctrl+E\nRuns the encoder and validator first.",
                );
                let render = render.on_hover_text(
                    "Render a 240 × 296 preview PNG at the preview time  ·  Ctrl+R",
                );
                let _upload = upload.on_hover_text("Coming Soon");
                if export.clicked() {
                    pending = Some(ActionKind::Export);
                } else if render.clicked() {
                    pending = Some(ActionKind::Render);
                }
            });

        // -- scrollable sections --------------------------------------------
        if let Some(b) = self.builder.as_mut() {
            let bg_summary = if b.project.background.image.is_some() {
                "Image".to_string()
            } else {
                "Solid colour".to_string()
            };
            let el_summary = match b.project.elements.len() {
                0 => "None".to_string(),
                1 => "1 element".to_string(),
                n => format!("{n} elements"),
            };
            let face_name = b
                .fonts
                .get(&b.project.fonts.face_font)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| "Face font".to_string());

            ScrollArea::vertical()
                .id_salt("builder_sidebar_scroll")
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin {
                            left: PAD_X,
                            right: PAD_X,
                            top: 8,
                            bottom: 18,
                        })
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);

                            if let Some(reason) = b.read_only.clone() {
                                read_only_banner(ui, &reason);
                                ui.add_space(2.0);
                            }

                            // Background ---------------------------------------
                            if accordion_header(ui, b.sec_background, "Background", &bg_summary) {
                                b.sec_background = !b.sec_background;
                            }
                            if b.sec_background {
                                section_body(ui, |ui| background_body(ui, b, &mut fx));
                                section_gap(ui);
                            }

                            // Elements -----------------------------------------
                            if accordion_header(ui, b.sec_elements, "Elements", &el_summary) {
                                b.sec_elements = !b.sec_elements;
                            }
                            if b.sec_elements {
                                section_body(ui, |ui| elements_body(ui, b, &mut fx));
                                section_gap(ui);
                            }

                            // Fonts --------------------------------------------
                            if accordion_header(ui, b.sec_fonts, "Fonts", &face_name) {
                                b.sec_fonts = !b.sec_fonts;
                            }
                            if b.sec_fonts {
                                section_body(ui, |ui| fonts_body(ui, b, &mut fx));
                                section_gap(ui);
                            }
                        });
                });
        }

        // -- effects that need `&mut self` after the builder borrow ---------
        if fx.import_background {
            self.choose_background_image(&ctx);
        }
        if fx.remove_background {
            self.remove_background();
        }
        if let Some(id) = fx.set_face_font.take() {
            self.set_face_font(&id);
        }
        if let Some(id) = fx.remove_font.take() {
            self.remove_font(&id);
        }
        if fx.import_font {
            self.choose_font_file(&ctx);
        }
        if fx.auto_fit {
            self.auto_fit_from_ui(&ctx, None);
        }

        pending
    }

    fn choose_background_image(&mut self, ctx: &egui::Context) {
        let mut dlg = rfd::FileDialog::new()
            .set_title("Choose background image")
            .add_filter(
                "Images (PNG, JPEG, WebP, BMP)",
                &["png", "jpg", "jpeg", "webp", "bmp"],
            );
        if let Some(dir) = self.settings.last_import_dir.as_deref() {
            if !dir.is_empty() {
                dlg = dlg.set_directory(dir);
            }
        }
        if let Some(path) = dlg.pick_file() {
            self.import_background_from_path(ctx, &path);
        }
    }

    fn choose_font_file(&mut self, ctx: &egui::Context) {
        let mut dlg = rfd::FileDialog::new()
            .set_title("Import font")
            .add_filter("Fonts (TTF, OTF, TTC)", &["ttf", "otf", "ttc"]);
        if let Some(dir) = self.settings.last_import_dir.as_deref() {
            if !dir.is_empty() {
                dlg = dlg.set_directory(dir);
            }
        }
        if let Some(path) = dlg.pick_file() {
            self.import_font_from_path(ctx, &path);
        }
    }
}

// ---------------------------------------------------------------------------
// Small painted helpers
// ---------------------------------------------------------------------------

/// Shorten `text` with an ellipsis until it fits in `max_w`.
fn truncate_to_width(
    painter: &egui::Painter,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_w: f32,
) -> String {
    if painter
        .layout_no_wrap(text.to_string(), font.clone(), color)
        .size()
        .x
        <= max_w
    {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let mut cand: String = chars.iter().collect();
        cand.push('…');
        if painter
            .layout_no_wrap(cand.clone(), font.clone(), color)
            .size()
            .x
            <= max_w
        {
            return cand;
        }
    }
    String::new()
}

/// Full-width accordion header: chevron, title (left) and summary (right).
fn accordion_header(ui: &mut Ui, open: bool, title: &str, summary: &str) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter();
    let hovered = resp.hovered();
    if hovered {
        painter.rect_filled(rect, CornerRadius::same(8), theme::CARD);
    }
    let chev = if open {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let chev_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 12.0, rect.center().y),
        Vec2::splat(14.0),
    );
    theme::paint_icon(
        painter,
        chev_rect,
        chev,
        if hovered || open {
            theme::TEXT
        } else {
            theme::MUTED
        },
    );

    let title_font = theme::font_w(14.5, Weight::Medium);
    let title_galley = painter.layout_no_wrap(title.to_string(), title_font, theme::TEXT);
    let title_w = title_galley.size().x;
    let title_x = rect.left() + 28.0;
    painter.galley(
        Pos2::new(title_x, rect.center().y - title_galley.size().y / 2.0),
        title_galley,
        theme::TEXT,
    );

    if !summary.is_empty() {
        let sfont = theme::font(11.5);
        let avail = (rect.right() - 6.0 - (title_x + title_w + 10.0)).max(0.0);
        if avail > 12.0 {
            let shown = truncate_to_width(painter, summary, sfont.clone(), theme::FAINT, avail);
            let sg = painter.layout_no_wrap(shown, sfont, theme::FAINT);
            painter.galley(
                Pos2::new(
                    rect.right() - 6.0 - sg.size().x,
                    rect.center().y - sg.size().y / 2.0,
                ),
                sg,
                theme::FAINT,
            );
        }
    }
    if resp.has_focus() {
        painter.rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.5, theme::ACCENT),
            StrokeKind::Inside,
        );
    }
    resp.clicked()
}

fn section_body(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .inner_margin(Margin {
            left: 4,
            right: 2,
            top: 0,
            bottom: 2,
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);
            add(ui);
        });
}

fn section_gap(ui: &mut Ui) {
    ui.add_space(2.0);
    crate::divider(ui, 0.0, 0.0);
    ui.add_space(2.0);
}

fn read_only_banner(ui: &mut Ui, reason: &str) {
    egui::Frame::new()
        .fill(theme::WARN_SOFT)
        .stroke(Stroke::new(1.0, theme::WARN))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
            ui.horizontal(|ui| {
                theme::icon_widget(ui, Icon::Lock, 16.0, theme::WARN);
                ui.add(
                    Label::new(
                        RichText::new("Read-only project")
                            .font(theme::font_w(12.5, Weight::Medium))
                            .color(theme::WARN),
                    )
                    .wrap(),
                );
            });
            ui.add(
                Label::new(
                    RichText::new(reason)
                        .font(theme::font(11.5))
                        .color(theme::TEXT),
                )
                .wrap(),
            );
        });
}

/// A small inline note with an icon, e.g. errors under fields.
fn inline_note(ui: &mut Ui, icon: Icon, color: Color32, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 2.0);
        let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
        theme::paint_icon(ui.painter(), r, icon, color);
        ui.add(Label::new(RichText::new(text).font(theme::font(11.5)).color(color)).wrap());
    });
}

fn error_note(ui: &mut Ui, text: &str) {
    inline_note(ui, Icon::Warning, theme::DANGER, text);
}

fn hint_note(ui: &mut Ui, text: &str) {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(theme::font(11.5))
                .color(theme::MUTED),
        )
        .wrap(),
    );
}

/// A validated inline `#RRGGBB` field. Returns the new canonical hex string
/// when a valid value was committed on Enter or blur.
fn hex_field(
    ui: &mut Ui,
    slot: &mut Option<HexEdit>,
    id: &str,
    canonical: &str,
    width: f32,
) -> Option<String> {
    let wid = Id::unique(id);
    let focused = ui.memory(|m| m.has_focus(wid));
    let resync = match slot.as_ref() {
        None => true,
        Some(e) => !focused && e.error.is_none() && !e.focus && e.buf != canonical,
    };
    if resync {
        *slot = Some(HexEdit {
            id: id.to_string(),
            buf: canonical.to_string(),
            error: None,
            focus: false,
        });
    }
    let entry = slot.as_mut().expect("hex edit was just initialised");
    let resp = ui.add(
        TextEdit::singleline(&mut entry.buf)
            .id(wid)
            .desired_width(width)
            .char_limit(7)
            .hint_text("#RRGGBB")
            .margin(Margin::symmetric(8, 6)),
    );
    if entry.focus {
        resp.request_focus();
        entry.focus = false;
    }
    let mut out = None;
    if resp.lost_focus() {
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            entry.buf = canonical.to_string();
            entry.error = None;
        } else {
            match platform::parse_hex_rgb(&entry.buf) {
                Some(rgb) => {
                    let new_hex = platform::format_hex_rgb(rgb);
                    entry.buf = new_hex.clone();
                    entry.error = None;
                    if new_hex != canonical {
                        out = Some(new_hex);
                    }
                }
                None => {
                    entry.error = Some("Use a hex colour like #7BE0B0.".to_string());
                }
            }
        }
    }
    out
}

fn hex_error_note(ui: &mut Ui, slot: &Option<HexEdit>) {
    let msg = slot.as_ref().and_then(|e| e.error.clone());
    if let Some(msg) = msg {
        error_note(ui, &msg);
    }
}

/// A pill-shaped segmented control. Returns the newly selected index.
fn segmented(
    ui: &mut Ui,
    id_salt: &str,
    labels: &[&str],
    tips: &[&str],
    selected: usize,
) -> Option<usize> {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
    let painter = ui.painter().clone();
    crate::segmented_bg(&painter, rect);
    let inner = rect.shrink(2.0);
    let n = labels.len().max(1);
    let seg_w = inner.width() / n as f32;
    let font = theme::font_w(11.5, Weight::Medium);
    let enabled = ui.is_enabled();
    let mut clicked_idx = None;
    for (i, label) in labels.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(inner.left() + seg_w * i as f32, inner.top()),
            Vec2::new(seg_w, inner.height()),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id((id_salt, i)),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let sel = i == selected;
        let hovered = enabled && resp.hovered();
        if sel {
            painter.rect(
                r,
                CornerRadius::same(6),
                theme::ACCENT_SOFT,
                Stroke::new(1.0, theme::ACCENT),
                StrokeKind::Inside,
            );
        } else if hovered {
            painter.rect_filled(r, CornerRadius::same(6), theme::CARD);
        }
        if resp.has_focus() && enabled {
            painter.rect_stroke(
                r,
                CornerRadius::same(6),
                Stroke::new(1.5, theme::ACCENT),
                StrokeKind::Inside,
            );
        }
        let col = if !enabled {
            theme::FAINT
        } else if sel {
            theme::ACCENT
        } else if hovered {
            theme::TEXT
        } else {
            theme::MUTED
        };
        painter.text(r.center(), Align2::CENTER_CENTER, *label, font.clone(), col);
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let resp = if let Some(tip) = tips.get(i) {
            resp.on_hover_text(*tip)
        } else {
            resp
        };
        if resp.clicked() && enabled && !sel {
            clicked_idx = Some(i);
        }
    }
    clicked_idx
}

/// A labelled slider whose drag is coalesced into one undo step.
#[allow(clippy::too_many_arguments)]
fn slider_row(
    ui: &mut Ui,
    b: &mut BuilderState,
    label: &str,
    value: f64,
    readout: &str,
    min: f64,
    max: f64,
    step: f64,
    apply: impl Fn(&mut Project, f64),
) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::font(12.5),
        theme::MUTED,
    );
    painter.text(
        Pos2::new(rect.right(), rect.center().y),
        Align2::RIGHT_CENTER,
        readout,
        theme::font_w(12.0, Weight::Medium),
        theme::TEXT,
    );
    let mut v = value.clamp(min, max);
    let resp = ui.add(
        Slider::new(&mut v, min..=max)
            .step_by(step)
            .show_value(false),
    );
    if resp.drag_started() {
        b.begin_tx();
    }
    if resp.changed() {
        let clamped = v.clamp(min, max);
        b.edit_live(|p| apply(p, clamped));
    }
    if resp.drag_stopped() {
        b.commit_tx();
    }
}

// ---------------------------------------------------------------------------
// Font previews (digits rasterised in the actual typeface)
// ---------------------------------------------------------------------------

/// A small "10:09" preview rendered in `font` and cached as a texture.
fn font_preview_tex(ctx: &egui::Context, font: &FontInfo, size_px: u32) -> Option<TextureHandle> {
    let key = Id::unique(("dawatchface_font_preview_tex", font.id.clone(), size_px));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(key)) {
        return Some(t);
    }
    let dm = rasterise_digits(&font.bytes, size_px).ok()?;
    let w = dm.w as usize;
    let h = dm.h as usize;
    if w == 0 || h == 0 || dm.masks.len() < 10 {
        return None;
    }
    let gap = (w / 5).max(1);
    let colon_w = (w / 3).max(2);
    let total_w = 4 * w + colon_w + 4 * gap;
    let mut rgba = vec![0u8; total_w * h * 4];
    let put_digit = |digit: usize, ox: usize, rgba: &mut Vec<u8>| {
        let m = &dm.masks[digit];
        for yy in 0..h {
            for xx in 0..w {
                let a = m[yy * w + xx];
                if a != 0 {
                    let i = (yy * total_w + ox + xx) * 4;
                    rgba[i] = a;
                    rgba[i + 1] = a;
                    rgba[i + 2] = a;
                    rgba[i + 3] = a;
                }
            }
        }
    };
    // "10:09": premultiplied white with the glyph coverage as alpha.
    let mut x = 0usize;
    put_digit(1, x, &mut rgba);
    x += w + gap;
    put_digit(0, x, &mut rgba);
    x += w + gap;
    let dot = (w / 5).max(2);
    let dot_x = x + colon_w.saturating_sub(dot) / 2;
    for frac in [0.38_f32, 0.66_f32] {
        let cy = (h as f32 * frac) as usize;
        let y0 = cy.saturating_sub(dot / 2);
        for yy in y0..(y0 + dot).min(h) {
            for xx in dot_x..(dot_x + dot).min(total_w) {
                let i = (yy * total_w + xx) * 4;
                rgba[i] = 255;
                rgba[i + 1] = 255;
                rgba[i + 2] = 255;
                rgba[i + 3] = 255;
            }
        }
    }
    x += colon_w + gap;
    put_digit(0, x, &mut rgba);
    x += w + gap;
    put_digit(9, x, &mut rgba);

    let img = ColorImage::from_rgba_premultiplied([total_w, h], &rgba);
    let tex = ctx.load_texture(
        format!("dawatchface_font_{}_{}", size_px, font.id),
        img,
        TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(key, tex.clone()));
    Some(tex)
}

/// Allocate and paint a "10:09" preview at `height`, tinted `tint`.
fn font_preview(ui: &mut Ui, font: &FontInfo, height: f32, tint: Color32) -> Rect {
    let tex = font_preview_tex(ui.ctx(), font, 26);
    let (w, tex) = match tex {
        Some(t) => {
            let s = t.resolution();
            let w = height * (s[0] as f32 / s[1].max(1) as f32);
            (w, Some(t))
        }
        None => (0.0, None),
    };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    if let Some(t) = tex {
        ui.painter().image(
            t.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
    }
    rect
}

/// One row inside a font dropdown: preview, name and source (right).
fn font_row(ui: &mut Ui, font: &FontInfo, label: &str, sub: &str, selected: bool) -> Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter().clone();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(6), theme::ACCENT_SOFT);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(6), theme::CARD_HOVER);
    }
    let tint = if selected { theme::ACCENT } else { theme::TEXT };
    let mut px = rect.left() + 8.0;
    if let Some(t) = font_preview_tex(ui.ctx(), font, 24) {
        let s = t.resolution();
        let (tw, th) = (s[0] as f32, s[1].max(1) as f32);
        // Fit the preview inside a fixed 58 x 19 box while keeping its aspect
        // ratio, so tall or wide glyph sets are never stretched.
        let scale = (58.0 / tw).min(19.0 / th);
        let (pw, ph) = ((tw * scale).max(1.0), (th * scale).max(1.0));
        let pr = Rect::from_min_size(Pos2::new(px, rect.center().y - ph / 2.0), Vec2::new(pw, ph));
        painter.image(
            t.id(),
            pr,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
        px += pw + 10.0;
    }
    let sub_font = theme::font(11.0);
    let sg = painter.layout_no_wrap(sub.to_string(), sub_font, theme::FAINT);
    let sx = rect.right() - 8.0 - sg.size().x;
    painter.galley(
        Pos2::new(sx, rect.center().y - sg.size().y / 2.0),
        sg,
        theme::FAINT,
    );
    let lfont = theme::font_w(12.5, Weight::Medium);
    let avail = (sx - 8.0 - px).max(12.0);
    let shown = truncate_to_width(&painter, label, lfont.clone(), tint, avail);
    let lg = painter.layout_no_wrap(shown, lfont, tint);
    painter.galley(Pos2::new(px, rect.center().y - lg.size().y / 2.0), lg, tint);
    if hovered || selected {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

enum FontPick {
    Unchanged,
    UseFace,
    Font(String),
    AddFont,
}

/// Shared font dropdown. `selected_id == None` means "Use face font" (only
/// meaningful when `allow_use_face` is set).
#[allow(clippy::too_many_arguments)]
fn font_picker(
    ui: &mut Ui,
    id_salt: &str,
    fonts: &FontStore,
    face_font: &FontInfo,
    current_text: &str,
    selected_id: Option<&str>,
    allow_use_face: bool,
    allow_add: bool,
    width: f32,
) -> FontPick {
    let mut pick = FontPick::Unchanged;
    ComboBox::from_id_salt(id_salt)
        .width(width)
        .selected_text(current_text.to_string())
        .show_ui(ui, |ui| {
            ui.set_min_width((width - 18.0).max(160.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            if allow_use_face {
                let sel = selected_id.is_none();
                if font_row(ui, face_font, "Use face font", &face_font.name, sel).clicked() {
                    pick = FontPick::UseFace;
                    ui.close();
                }
            }
            for f in fonts.iter() {
                let sel = selected_id == Some(f.id.as_str());
                if font_row(ui, f, &f.name, f.source.label(), sel).clicked() {
                    pick = FontPick::Font(f.id.clone());
                    ui.close();
                }
            }
            if allow_add {
                ui.separator();
                if font_row(ui, face_font, "Add font…", "TTF · OTF · TTC", false).clicked() {
                    pick = FontPick::AddFont;
                    ui.close();
                }
            }
        });
    pick
}

// ---------------------------------------------------------------------------
// Background section
// ---------------------------------------------------------------------------

fn paint_preview_pill(painter: &egui::Painter, rect: Rect, text: &str) {
    let font = theme::font(11.0);
    let g = painter.layout_no_wrap(text.to_string(), font, theme::TEXT);
    let size = g.size();
    let pill = Rect::from_min_size(
        Pos2::new(rect.left() + 8.0, rect.bottom() - 8.0 - size.y - 8.0),
        size + Vec2::new(16.0, 8.0),
    );
    painter.rect(
        pill,
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(0xF9, 0xF9, 0xFF, 236),
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );
    painter.galley(pill.min + Vec2::new(8.0, 4.0), g, theme::TEXT);
}

fn background_body(ui: &mut Ui, b: &mut BuilderState, fx: &mut SideEffects) {
    let editable = b.read_only.is_none();
    ui.add_enabled_ui(editable, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);

        // 1. Source preview ------------------------------------------------
        let w = ui.available_width();
        let ph = (w * 9.0 / 16.0).clamp(120.0, 190.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, ph), Sense::hover());
        let painter = ui.painter().clone();
        let has_image = b.project.background.image.is_some();
        let fallback = b.project.background.fallback_colour.clone();
        let fb = Rgb565::from_hex(&fallback)
            .map(|c| c.to_rgb8())
            .unwrap_or([0, 0, 0]);
        let fb_col = Color32::from_rgb(fb[0], fb[1], fb[2]);
        painter.rect(
            rect,
            CornerRadius::same(10),
            theme::INSET,
            Stroke::new(1.0, theme::BORDER),
            StrokeKind::Inside,
        );
        let inner = rect.shrink(2.0);
        match (has_image, b.bg_source_tex.as_ref()) {
            (true, Some(tex)) => {
                let s = tex.resolution();
                let (tw, th) = (s[0] as f32, s[1] as f32);
                let (u0, v0, u1, v1) = if tw > 0.0 && th > 0.0 {
                    let target = inner.width() / inner.height().max(1.0);
                    let src = tw / th;
                    if src > target {
                        let frac = target / src;
                        let off = (1.0 - frac) * 0.5;
                        (off, 0.0, off + frac, 1.0)
                    } else {
                        let frac = src / target;
                        let off = (1.0 - frac) * 0.5;
                        (0.0, off, 1.0, off + frac)
                    }
                } else {
                    (0.0, 0.0, 1.0, 1.0)
                };
                let uv = Rect::from_min_max(Pos2::new(u0, v0), Pos2::new(u1, v1));
                let clipped = painter.with_clip_rect(inner.intersect(painter.clip_rect()));
                clipped.image(tex.id(), inner, uv, Color32::WHITE);
            }
            (true, None) => {
                painter.rect_filled(inner, CornerRadius::same(8), theme::INSET);
                theme::paint_icon(
                    &painter,
                    Rect::from_center_size(rect.center(), Vec2::splat(28.0)),
                    Icon::Image,
                    theme::FAINT,
                );
            }
            (false, _) => {
                painter.rect_filled(inner, CornerRadius::same(8), fb_col);
            }
        }
        let caption = if has_image {
            if b.bg_source_error.is_some() {
                "Source image unavailable"
            } else {
                "Source image"
            }
        } else {
            "Solid fallback colour"
        };
        paint_preview_pill(&painter, rect, caption);

        if let Some(err) = b.bg_source_error.clone() {
            inline_note(
                ui,
                Icon::Warning,
                theme::WARN,
                &format!("The background image could not be loaded: {err}"),
            );
        }

        // 2. Choose / Remove -----------------------------------------------
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let choose = theme::button(ui, Some(Icon::Image), "Choose image…", BtnKind::Secondary);
            if choose
                .on_hover_text(
                    "PNG, JPEG, WebP or BMP. The image is copied into the project's assets and the background settings reset to defaults.",
                )
                .clicked()
            {
                fx.import_background = true;
            }
            ui.add_enabled_ui(has_image, |ui| {
                let rm = theme::button(ui, Some(Icon::Trash), "Remove", BtnKind::Ghost);
                let rm = rm.on_hover_text("Return to a solid colour background");
                let rm = rm.on_disabled_hover_text("There is no image to remove");
                if rm.clicked() {
                    fx.remove_background = true;
                }
            });
        });

        // 3. Fallback / solid colour --------------------------------------
        theme::caption(ui, "FALLBACK COLOUR");
        let mut hex_now = b.project.background.fallback_colour.clone();
        let mut rgb = platform::parse_hex_rgb(&hex_now).unwrap_or([0, 0, 0]);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let sw = ui.color_edit_button_srgb(&mut rgb);
            let sw = sw.on_hover_text("Pick the fallback / solid colour");
            if sw.changed() {
                hex_now = platform::format_hex_rgb(rgb);
                b.bg_hex = None;
                let h = hex_now.clone();
                b.edit(|p| p.background.fallback_colour = h);
            }
            if let Some(new_hex) = hex_field(ui, &mut b.bg_hex, "bg_hex_field", &hex_now, 92.0) {
                if new_hex != hex_now {
                    hex_now = new_hex.clone();
                    b.edit(|p| p.background.fallback_colour = new_hex);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let stored = Rgb565::from_hex(&hex_now)
                    .map(|c| c.to_hex())
                    .unwrap_or_else(|| "#000000".to_string());
                let label = ui.add(
                    Label::new(
                        RichText::new(format!("Stored {stored}"))
                            .font(theme::font(11.0))
                            .color(theme::FAINT),
                    )
                    .truncate(),
                );
                let _ = label.on_hover_text(
                    "The colour stored in the pack after RGB565 quantisation (5/6/5 bits). Used when there is no image and as the matte behind transparent pixels.",
                );
            });
        });
        hex_error_note(ui, &b.bg_hex);

        // 4. Blur slider ---------------------------------------------------
        ui.add_space(2.0);
        let blur = b.project.background.blur_sigma.clamp(0.0, MAX_BLUR);
        let blur_readout = format!("{:.0} px", blur.round());
        slider_row(ui, b, "Blur", blur, &blur_readout, 0.0, MAX_BLUR, 1.0, |p, v| {
            p.background.blur_sigma = v.clamp(0.0, MAX_BLUR);
        });

        // 5. Fit -----------------------------------------------------------
        ui.add_space(2.0);
        theme::caption(ui, "FIT");
        let fit_idx = match b.project.background.fit {
            FitMode::Cover => 0,
            FitMode::Stretch => 1,
        };
        if let Some(i) = segmented(
            ui,
            "bg_fit_seg",
            &["Fill (cover)", "Stretch"],
            &[
                "Centre-crops the image to 240 × 296 around the focal point.",
                "Scales the image non-uniformly to fill 240 × 296.",
            ],
            fit_idx,
        ) {
            let mode = if i == 0 {
                FitMode::Cover
            } else {
                FitMode::Stretch
            };
            b.edit(|p| p.background.fit = mode);
        }
        if b.project.background.fit == FitMode::Cover {
            focal_pad(ui, b);
        }

        // 6. Darken slider -------------------------------------------------
        ui.add_space(2.0);
        let dk = b.project.background.darken.clamp(0.0, MAX_DARKEN);
        let dk_readout = format!("{:.0} %", (dk * 100.0).round());
        slider_row(
            ui,
            b,
            "Darken",
            dk * 100.0,
            &dk_readout,
            0.0,
            MAX_DARKEN * 100.0,
            1.0,
            |p, v| {
                p.background.darken = (v / 100.0).clamp(0.0, MAX_DARKEN);
            },
        );

        // 7. Watch optimisation --------------------------------------------
        ui.add_space(2.0);
        theme::caption(ui, "WATCH OPTIMISATION");
        egui::Frame::new()
            .fill(theme::INSET)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);
                ui.horizontal(|ui| {
                    ui.add(Label::new(
                        RichText::new("Colours")
                            .font(theme::font(12.5))
                            .color(theme::TEXT),
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut cols = b.project.background.colours;
                        let r = ui.add(
                            DragValue::new(&mut cols)
                                .range(2..=64)
                                .speed(0.25),
                        );
                        if r.drag_started() {
                            b.begin_tx();
                        }
                        if r.changed() {
                            let c = cols.clamp(2, 64);
                            b.edit_live(|p| p.background.colours = c);
                        }
                        if r.drag_stopped() {
                            b.commit_tx();
                        }
                        let _ = r.on_hover_text(
                            "Number of colours kept in the processed background (2–64).",
                        );
                    });
                });
                let mut dither = b.project.background.dither;
                let cb = ui.checkbox(
                    &mut dither,
                    RichText::new("Dither")
                        .font(theme::font(12.5))
                        .color(theme::TEXT),
                );
                if cb.changed() {
                    b.edit(|p| p.background.dither = dither);
                }
                let _ = cb.on_hover_text(
                    "Off by default: Floyd–Steinberg dithering adds noise and usually makes the compressed image larger.",
                );
                ui.add(
                    Label::new(
                        RichText::new(
                            "Keeps the background inside the watch's 64 KB image limit while staying smooth. Dithering is off by default because it usually increases the compressed size.",
                        )
                        .font(theme::font(11.0))
                        .color(theme::MUTED),
                    )
                    .wrap(),
                );
            });

        // 8. Budget badge / Auto-fit ---------------------------------------
        budget_badge(ui, b, fx);
    });
}

/// 240:296 focal point pad: preview crop with a draggable dot.
fn focal_pad(ui: &mut Ui, b: &mut BuilderState) {
    const PAD_W: f32 = 116.0;
    const PAD_H: f32 = PAD_W * (CANVAS_H as f32 / CANVAS_W as f32);
    let editable = b.read_only.is_none();
    let (fx64, fy64) = (b.project.background.focal.x, b.project.background.focal.y);
    let fx = fx64.clamp(0.0, 1.0) as f32;
    let fy = fy64.clamp(0.0, 1.0) as f32;
    let centred = (fx64 - 0.5).abs() < 0.0005 && (fy64 - 0.5).abs() < 0.0005;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(PAD_W, PAD_H),
            if editable {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            },
        );
        let painter = ui.painter().clone();
        painter.rect_filled(rect, CornerRadius::same(8), theme::INSET);
        let inner = rect.shrink(1.5);
        if let Some(tex) = b.bg_source_tex.as_ref() {
            let s = tex.resolution();
            let (iw, ih) = (s[0] as u32, s[1] as u32);
            if iw > 0 && ih > 0 {
                let (sx, sy, sw, sh) = cover_crop(iw, ih, [fx, fy]);
                if sw > 0 && sh > 0 {
                    let uv = Rect::from_min_max(
                        Pos2::new(sx as f32 / iw as f32, sy as f32 / ih as f32),
                        Pos2::new((sx + sw) as f32 / iw as f32, (sy + sh) as f32 / ih as f32),
                    );
                    let clipped = painter.with_clip_rect(inner.intersect(painter.clip_rect()));
                    clipped.image(tex.id(), inner, uv, Color32::from_white_alpha(225));
                }
            }
        } else {
            painter.rect_filled(inner, CornerRadius::same(7), theme::CARD);
            theme::paint_icon(
                &painter,
                Rect::from_center_size(rect.center(), Vec2::splat(22.0)),
                Icon::Image,
                theme::FAINT,
            );
        }

        let dot = Pos2::new(
            rect.left() + rect.width() * fx,
            rect.top() + rect.height() * fy,
        );
        painter.line_segment(
            [
                Pos2::new(rect.left() + 3.0, dot.y),
                Pos2::new(rect.right() - 3.0, dot.y),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x1D, 0x1B, 0x20, 140)),
        );
        painter.line_segment(
            [
                Pos2::new(dot.x, rect.top() + 3.0),
                Pos2::new(dot.x, rect.bottom() - 3.0),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x1D, 0x1B, 0x20, 140)),
        );
        painter.circle_filled(dot, 7.5, Color32::from_black_alpha(120));
        painter.circle_filled(dot, 5.5, theme::ACCENT);
        painter.circle_stroke(dot, 5.5, Stroke::new(1.5, Color32::WHITE));

        let active = editable && (resp.hovered() || resp.dragged());
        painter.rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(
                1.0,
                if active {
                    theme::ACCENT
                } else {
                    theme::BORDER_STRONG
                },
            ),
            StrokeKind::Inside,
        );
        if resp.has_focus() && editable {
            painter.rect_stroke(
                rect.expand(1.5),
                CornerRadius::same(10),
                Stroke::new(1.5, theme::ACCENT),
                StrokeKind::Outside,
            );
        }

        if editable {
            if resp.drag_started() {
                b.begin_tx();
            }
            if resp.dragged() || resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let nx = (((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64
                        * 1000.0)
                        .round()
                        / 1000.0;
                    let ny = (((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0) as f64
                        * 1000.0)
                        .round()
                        / 1000.0;
                    b.edit_live(|p| {
                        p.background.focal.x = nx;
                        p.background.focal.y = ny;
                    });
                }
            }
            if resp.drag_stopped() {
                b.commit_tx();
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            } else if resp.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
        }
        let _ = resp.on_hover_text(if editable {
            "Drag the dot to choose which part of the image stays in frame."
        } else {
            "Read-only projects cannot be edited."
        });

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
            ui.add(Label::new(
                RichText::new("Focal point")
                    .font(theme::font_w(12.5, Weight::Medium))
                    .color(theme::TEXT),
            ));
            let pct_x = (fx * 100.0).round() as i32;
            let pct_y = (fy * 100.0).round() as i32;
            ui.add(
                Label::new(
                    RichText::new(format!("{pct_x}% across · {pct_y}% down"))
                        .font(theme::font(11.5))
                        .color(theme::MUTED),
                )
                .wrap(),
            );
            ui.add(
                Label::new(
                    RichText::new("Used with Fill (cover) to pick the crop centre.")
                        .font(theme::font(11.0))
                        .color(theme::FAINT),
                )
                .wrap(),
            );
            if !centred {
                ui.add_space(2.0);
                ui.add_enabled_ui(editable, |ui| {
                    if theme::button(ui, None, "Reset to centre", BtnKind::Ghost).clicked() {
                        b.edit(|p| {
                            p.background.focal.x = 0.5;
                            p.background.focal.y = 0.5;
                        });
                    }
                });
            }
        });
    });
}

/// Background budget badge with the Auto-fit button when the image is over
/// the watch's 64 KB image limit.
fn budget_badge(ui: &mut Ui, b: &BuilderState, fx: &mut SideEffects) {
    let computing = b.is_computing();
    let mut fill = theme::CARD;
    let mut border = theme::BORDER;
    let mut fg = theme::MUTED;
    let mut icon = Icon::Info;
    let mut text = String::from("Background size is checked after the first render.");
    let mut over = false;
    if let Some(st) = b.comp.as_ref().map(|c| &c.stats) {
        match st.bg_blob_len {
            Some(len) if st.bg_fits => {
                fill = theme::ACCENT_SOFT;
                border = theme::ACCENT;
                fg = theme::ACCENT;
                icon = Icon::Check;
                text = format!(
                    "Background image {} / 64 KB, fits",
                    platform::format_kb(len)
                );
            }
            Some(len) => {
                fill = theme::DANGER_SOFT;
                border = theme::DANGER;
                fg = theme::DANGER;
                icon = Icon::Warning;
                over = true;
                text = format!(
                    "Background image {} / 64 KB, over limit",
                    platform::format_kb(len)
                );
            }
            None => {
                fill = theme::DANGER_SOFT;
                border = theme::DANGER;
                fg = theme::DANGER;
                icon = Icon::Warning;
                over = true;
                text = "Background image cannot fit the watch's 64 KB image limit.".to_string();
            }
        }
    }

    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
                if computing {
                    ui.add(egui::Spinner::new().size(12.0).color(fg));
                } else {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    theme::paint_icon(ui.painter(), r, icon, fg);
                }
                ui.add(
                    Label::new(
                        RichText::new(&text)
                            .font(theme::font_w(12.0, Weight::Medium))
                            .color(fg),
                    )
                    .wrap(),
                );
            });
            if let Some(msg) = &b.auto_fit_message {
                ui.add(
                    Label::new(
                        RichText::new(msg)
                            .font(theme::font(11.0))
                            .color(theme::WARN),
                    )
                    .wrap(),
                );
            }
            if over && !computing {
                ui.add_space(2.0);
                let enabled = !b.computing_autofit && b.read_only.is_none();
                ui.add_enabled_ui(enabled, |ui| {
                    let label = if b.computing_autofit {
                        "Searching for settings…"
                    } else {
                        "Auto-fit"
                    };
                    let resp = theme::button_sized(
                        ui,
                        Vec2::new(ui.available_width(), 30.0),
                        Some(Icon::Sparkle),
                        label,
                        BtnKind::Danger,
                    );
                    let resp = if b.computing_autofit {
                        resp
                    } else {
                        resp.on_hover_text(
                            "Searches more blur and fewer colours (and turns dithering off as a last resort) until the background fits in 64 KB, then writes those values into the controls.",
                        )
                    };
                    if resp.clicked() && enabled {
                        fx.auto_fit = true;
                    }
                });
            }
        });
}

// ---------------------------------------------------------------------------
// Elements section
// ---------------------------------------------------------------------------

fn elements_body(ui: &mut Ui, b: &mut BuilderState, fx: &mut SideEffects) {
    let selected_pos = b
        .selection
        .as_deref()
        .and_then(|id| b.project.elements.iter().position(|e| e.id == id));
    match selected_pos {
        Some(pos) => {
            let el = b.project.elements[pos].clone();
            element_editor(ui, b, &el, fx);
        }
        None => elements_list(ui, b),
    }
}

fn element_tile(
    ui: &mut Ui,
    w: f32,
    icon: Icon,
    label: &str,
    available: bool,
    enabled: bool,
    tooltip: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 58.0), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter().clone();
    let fill = if available {
        if hovered && enabled {
            theme::CARD_HOVER
        } else {
            theme::CARD
        }
    } else {
        theme::INSET
    };
    let stroke = if hovered && enabled && available {
        theme::BORDER_STRONG
    } else {
        theme::BORDER
    };
    painter.rect(
        rect,
        CornerRadius::same(8),
        fill,
        Stroke::new(1.0, stroke),
        StrokeKind::Inside,
    );
    if resp.has_focus() && available && enabled {
        painter.rect_stroke(
            rect.expand(1.5),
            CornerRadius::same(10),
            Stroke::new(1.5, theme::ACCENT),
            StrokeKind::Outside,
        );
    }
    let icon_col = if available && enabled {
        theme::ACCENT
    } else {
        theme::FAINT
    };
    theme::paint_icon(
        &painter,
        Rect::from_center_size(
            Pos2::new(rect.left() + 21.0, rect.top() + 19.0),
            Vec2::splat(15.0),
        ),
        icon,
        icon_col,
    );
    let label_col = if available && enabled {
        theme::TEXT
    } else {
        theme::MUTED
    };
    let lfont = theme::font_w(12.5, Weight::Medium);
    let avail_w = (rect.width() - 36.0 - 10.0).max(30.0);
    let shown = truncate_to_width(&painter, label, lfont.clone(), label_col, avail_w);
    painter.text(
        Pos2::new(rect.left() + 35.0, rect.top() + 19.0),
        Align2::LEFT_CENTER,
        shown,
        lfont,
        label_col,
    );
    if !available {
        let btxt = "Coming soon";
        let bfg = theme::FAINT;
        let bbg = theme::CARD;
        let bfont = theme::font_w(11.0, Weight::Medium);
        let bg_width = painter
            .layout_no_wrap(btxt.to_string(), bfont, bfg)
            .size()
            .x
            + 14.0;
        let brect = Rect::from_min_size(
            Pos2::new(rect.left() + 35.0, rect.bottom() - 9.0 - 18.0),
            Vec2::new(bg_width.min(rect.width() - 44.0), 18.0),
        );
        theme::paint_badge(&painter, brect, btxt, bfg, bbg);
    }

    if hovered {
        if available && enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        } else {
            ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
        }
    }
    resp.on_hover_text(tooltip)
}

struct LayerRow {
    id: String,
    name: String,
    is_time: bool,
}

fn elements_list(ui: &mut Ui, b: &mut BuilderState) {
    let editable = b.read_only.is_none();
    theme::caption(ui, "ADD ELEMENT");
    let avail = ui.available_width();
    let gap = 8.0;
    let tile_w = ((avail - gap) / 2.0).floor().max(104.0);
    let mut add_time = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
        let time_tip = if editable {
            "Add a digital time element."
        } else {
            "Read-only projects cannot be edited."
        };
        if element_tile(ui, tile_w, Icon::Clock, "Time", true, editable, time_tip).clicked()
            && editable
        {
            add_time = true;
        }
        let soon_tip = "This element type is not available yet.";
        let coming: [(Icon, &str); 8] = [
            (Icon::Calendar, "Date"),
            (Icon::Weekday, "Weekday"),
            (Icon::Steps, "Steps"),
            (Icon::Battery, "Battery"),
            (Icon::Weather, "Weather"),
            (Icon::Heart, "Heart rate (BPM)"),
            (Icon::Flame, "Calories"),
            (Icon::Route, "Distance"),
        ];
        for (icon, label) in coming {
            let _ = element_tile(ui, tile_w, icon, label, false, false, soon_tip);
        }
    });
    if add_time {
        b.add_time();
        return;
    }

    ui.add_space(3.0);
    let w = ui.available_width();
    let (hrect, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
    {
        let painter = ui.painter();
        painter.text(
            Pos2::new(hrect.left(), hrect.center().y),
            Align2::LEFT_CENTER,
            "LAYERS",
            theme::font_w(11.5, Weight::Medium),
            theme::MUTED,
        );
        painter.text(
            Pos2::new(hrect.right(), hrect.center().y),
            Align2::RIGHT_CENTER,
            "top row is in front",
            theme::font(11.0),
            theme::FAINT,
        );
    }

    let rows: Vec<LayerRow> = b
        .project
        .elements
        .iter()
        .rev()
        .map(|e| LayerRow {
            id: e.id.clone(),
            name: e.name.clone(),
            is_time: e.is_digital_time(),
        })
        .collect();
    if rows.is_empty() {
        egui::Frame::new()
            .fill(theme::INSET)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.add(
                    Label::new(
                        RichText::new(
                            "No elements yet. Add Time above, then drag it on the canvas to position it.",
                        )
                        .font(theme::font(11.5))
                        .color(theme::MUTED),
                    )
                    .wrap(),
                );
            });
        return;
    }

    let n = rows.len();
    let row_h = 40.0;
    let pitch = row_h + ui.spacing().item_spacing.y;
    let list_top = ui.cursor().top();
    let renaming = b.el_rename_id.clone();

    let mut sel_click: Option<String> = None;
    let mut del_click: Option<String> = None;
    let mut dbl_click: Option<String> = None;
    let mut rename_commit: Option<String> = None;
    let mut move_req: Option<(String, usize)> = None;
    let mut drag_started = false;
    let mut drag_stopped = false;

    for (r, row) in rows.iter().enumerate() {
        let proj_idx = n - 1 - r;
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::hover());
        let painter = ui.painter().clone();
        let selected = b.selection.as_deref() == Some(row.id.as_str());

        let handle_rect = Rect::from_min_size(rect.min, Vec2::new(24.0, rect.height()));
        let del_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 18.0, rect.center().y),
            Vec2::splat(26.0),
        );
        let body_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 24.0, rect.top()),
            Pos2::new(rect.right() - 34.0, rect.bottom()),
        );

        let handle_resp = ui.interact(
            handle_rect,
            ui.make_persistent_id(("layer_handle", &row.id)),
            if editable {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            },
        );
        let body_resp = ui.interact(
            body_rect,
            ui.make_persistent_id(("layer_body", &row.id)),
            if editable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let del_resp = ui.interact(
            del_rect,
            ui.make_persistent_id(("layer_delete", &row.id)),
            if editable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let is_dragged = handle_resp.dragged();
        let row_hovered =
            body_resp.hovered() || handle_resp.hovered() || del_resp.hovered() || is_dragged;

        // Row background.
        let fill = if selected || is_dragged {
            theme::ACCENT_SOFT
        } else if row_hovered {
            theme::CARD_HOVER
        } else {
            theme::CARD
        };
        let stroke = if selected || is_dragged {
            theme::ACCENT
        } else if row_hovered {
            theme::BORDER_STRONG
        } else {
            theme::BORDER
        };
        painter.rect(
            rect,
            CornerRadius::same(8),
            fill,
            Stroke::new(1.0, stroke),
            StrokeKind::Inside,
        );

        // Drag handle.
        let hcol = if is_dragged {
            theme::ACCENT
        } else if handle_resp.hovered() {
            theme::TEXT
        } else {
            theme::FAINT
        };
        theme::paint_icon(
            &painter,
            Rect::from_center_size(handle_rect.center(), Vec2::splat(13.0)),
            Icon::Grip,
            hcol,
        );

        // Type icon.
        let type_icon = if row.is_time {
            Icon::Clock
        } else {
            Icon::Layers
        };
        theme::paint_icon(
            &painter,
            Rect::from_center_size(
                Pos2::new(rect.left() + 36.0, rect.center().y),
                Vec2::splat(15.0),
            ),
            type_icon,
            if selected || is_dragged {
                theme::ACCENT
            } else {
                theme::MUTED
            },
        );

        // Name (or inline rename field).
        let name_x = rect.left() + 50.0;
        let name_w = (rect.right() - 36.0 - name_x).max(30.0);
        let is_renaming = renaming.as_deref() == Some(row.id.as_str());
        if is_renaming {
            let name_rect = Rect::from_min_size(
                Pos2::new(name_x, rect.top() + 5.0),
                Vec2::new(name_w, row_h - 10.0),
            );
            let lost = rename_field(ui, name_rect, b, &row.id, "layer_rename_edit", 12.5);
            if lost && b.el_rename_id.as_deref() == Some(row.id.as_str()) {
                rename_commit = Some(row.id.clone());
            }
        } else {
            let name_font = theme::font_w(12.5, Weight::Medium);
            let shown =
                truncate_to_width(&painter, &row.name, name_font.clone(), theme::TEXT, name_w);
            painter.text(
                Pos2::new(name_x, rect.center().y),
                Align2::LEFT_CENTER,
                shown,
                name_font,
                theme::TEXT,
            );
        }

        // Delete button.
        let del_hover = editable && del_resp.hovered();
        if del_hover {
            painter.rect_filled(del_rect, CornerRadius::same(6), theme::DANGER_SOFT);
        }
        theme::paint_icon(
            &painter,
            Rect::from_center_size(del_rect.center(), Vec2::splat(13.0)),
            Icon::Close,
            if del_hover {
                theme::DANGER
            } else if editable {
                theme::MUTED
            } else {
                theme::FAINT
            },
        );

        if editable {
            let del_resp = del_resp.on_hover_text("Delete element (Del)");
            if del_resp.clicked() {
                del_click = Some(row.id.clone());
            }
            if del_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            let body_resp = body_resp.on_hover_text("Click to edit · double-click to rename");
            if body_resp.double_clicked() {
                dbl_click = Some(row.id.clone());
            } else if body_resp.clicked() {
                sel_click = Some(row.id.clone());
            }
            if body_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            if handle_resp.drag_started() {
                drag_started = true;
            }
            if handle_resp.dragged() {
                if let Some(pos) = handle_resp.interact_pointer_pos() {
                    let target_r = (((pos.y - list_top) / pitch).floor() as i32)
                        .clamp(0, (n - 1) as i32) as usize;
                    let target_idx = n - 1 - target_r;
                    if target_idx != proj_idx {
                        move_req = Some((row.id.clone(), target_idx));
                    }
                }
            }
            if handle_resp.drag_stopped() {
                drag_stopped = true;
            }
            if handle_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            if handle_resp.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            let _ = handle_resp.on_hover_text("Drag to reorder · Alt+↑/↓ moves one step");
        }
    }

    // Apply the collected row interactions.
    if drag_started {
        b.begin_tx();
    }
    if let Some((id, target)) = move_req {
        let target = target.min(n.saturating_sub(1));
        b.edit_live(|p| {
            if let Some(cur) = p.elements.iter().position(|e| e.id == id) {
                if cur != target {
                    let el = p.elements.remove(cur);
                    let ins = target.min(p.elements.len());
                    p.elements.insert(ins, el);
                }
            }
        });
    }
    if drag_stopped {
        b.commit_tx();
    }
    if let Some(id) = rename_commit {
        let buf = b.el_rename_buf.clone().unwrap_or_default();
        commit_el_rename(b, &id, &buf);
    }
    if let Some(id) = dbl_click {
        start_el_rename(b, &id);
    } else if let Some(id) = sel_click {
        select_element(b, &id);
    }
    if let Some(id) = del_click {
        b.delete_element(&id);
    }
    if let Some(err) = b.el_rename_error.clone() {
        error_note(ui, &err);
    }
}

/// Select an element from the sidebar list, opening its editor.
fn select_element(b: &mut BuilderState, id: &str) {
    if !b.project.elements.iter().any(|e| e.id == id) {
        return;
    }
    if b.selection.as_deref() != Some(id) {
        b.selection = Some(id.to_string());
        b.el_hex = None;
        b.el_fit_error = None;
        b.rename_buf = None;
        b.el_rename_id = None;
        b.el_rename_buf = None;
        b.el_rename_error = None;
    }
}

fn start_el_rename(b: &mut BuilderState, id: &str) {
    let Some(el) = b.project.elements.iter().find(|e| e.id == id) else {
        return;
    };
    b.el_rename_id = Some(id.to_string());
    b.el_rename_buf = Some(el.name.clone());
    b.el_rename_focus = true;
    b.el_rename_error = None;
}

fn commit_el_rename(b: &mut BuilderState, id: &str, buf: &str) {
    let name = buf.trim();
    if name.is_empty() {
        b.el_rename_error = Some("Element name cannot be empty.".to_string());
        b.el_rename_buf = Some(buf.to_string());
        b.el_rename_focus = true;
        return;
    }
    if name.chars().count() > 60 {
        b.el_rename_error = Some("Element name must be 60 characters or fewer.".to_string());
        b.el_rename_buf = Some(buf.to_string());
        b.el_rename_focus = true;
        return;
    }
    let name = name.to_string();
    b.el_rename_id = None;
    b.el_rename_buf = None;
    b.el_rename_error = None;
    let unchanged = b
        .project
        .elements
        .iter()
        .any(|e| e.id == id && e.name == name);
    if !unchanged {
        let idc = id.to_string();
        b.edit(|p| {
            if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                e.name = name;
            }
        });
    }
}

/// Inline rename field for a layer row or the editor header. Returns true
/// when the field lost focus (the caller decides whether to commit).
fn rename_field(
    ui: &mut Ui,
    rect: Rect,
    b: &mut BuilderState,
    row_id: &str,
    field_id: &str,
    font_size: f32,
) -> bool {
    let mut buf = match b.el_rename_buf.clone() {
        Some(s) => s,
        None => b
            .project
            .elements
            .iter()
            .find(|e| e.id == row_id)
            .map(|e| e.name.clone())
            .unwrap_or_default(),
    };
    let mut cancel = false;
    let mut lost = false;
    crate::scope_at(ui, rect, Layout::left_to_right(Align::Center), |ui| {
        let r = ui.add(
            TextEdit::singleline(&mut buf)
                .id(Id::unique((field_id, row_id)))
                .desired_width((rect.width() - 2.0).max(24.0))
                .char_limit(60)
                .margin(Margin::symmetric(6, 3))
                .font(theme::font(font_size)),
        );
        if b.el_rename_focus {
            r.request_focus();
            b.el_rename_focus = false;
        }
        if r.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            cancel = true;
        } else if r.lost_focus() {
            lost = true;
        }
    });
    if cancel {
        b.el_rename_id = None;
        b.el_rename_buf = None;
        b.el_rename_error = None;
        return false;
    }
    b.el_rename_buf = Some(buf);
    if b.el_rename_error.is_some() {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(6),
            Stroke::new(1.0, theme::DANGER),
            StrokeKind::Outside,
        );
    }
    lost
}

// ---------------------------------------------------------------------------
// Element editor
// ---------------------------------------------------------------------------

fn element_editor(ui: &mut Ui, b: &mut BuilderState, el: &Element, fx: &mut SideEffects) {
    let editable = b.read_only.is_none();
    let id = el.id.clone();
    let is_time = el.is_digital_time();
    let geom = b.selected_geometry();
    let spec = el.time_spec();
    let n_elems = b.project.elements.len();
    let pos = b
        .project
        .elements
        .iter()
        .position(|e| e.id == id)
        .unwrap_or(0);

    // -- back link -----------------------------------------------------------
    let back = theme::button(ui, Some(Icon::ChevronLeft), "All elements", BtnKind::Ghost);
    if back
        .on_hover_text("Back to the add palette and layer list")
        .clicked()
    {
        b.selection = None;
        b.el_hex = None;
        b.el_fit_error = None;
        b.rename_buf = None;
        b.el_rename_id = None;
        b.el_rename_buf = None;
        b.el_rename_error = None;
        return;
    }

    // -- header: type icon, name (double-click / pencil to rename) -----------
    let w = ui.available_width();
    let (hrect, _) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::hover());
    let painter = ui.painter().clone();
    let type_icon = if is_time { Icon::Clock } else { Icon::Layers };
    theme::paint_icon(
        &painter,
        Rect::from_center_size(
            Pos2::new(hrect.left() + 9.0, hrect.center().y),
            Vec2::splat(16.0),
        ),
        type_icon,
        theme::ACCENT,
    );
    let is_renaming = b.el_rename_id.as_deref() == Some(id.as_str());
    if is_renaming {
        let name_rect = Rect::from_min_size(
            Pos2::new(hrect.left() + 24.0, hrect.top() + 2.0),
            Vec2::new((hrect.width() - 30.0).max(40.0), hrect.height() - 4.0),
        );
        let lost = rename_field(ui, name_rect, b, &id, "editor_rename_edit", 13.0);
        if lost && b.el_rename_id.as_deref() == Some(id.as_str()) {
            let buf = b.el_rename_buf.clone().unwrap_or_default();
            commit_el_rename(b, &id, &buf);
        }
    } else {
        let name_x = hrect.left() + 24.0;
        let edit_w = 26.0;
        let name_w = (hrect.right() - edit_w - 8.0 - name_x).max(30.0);
        let name_font = theme::font_w(14.5, Weight::Medium);
        let shown = truncate_to_width(&painter, &el.name, name_font.clone(), theme::TEXT, name_w);
        painter.text(
            Pos2::new(name_x, hrect.center().y),
            Align2::LEFT_CENTER,
            shown,
            name_font,
            theme::TEXT,
        );
        let name_rect = Rect::from_min_size(
            Pos2::new(name_x, hrect.top()),
            Vec2::new(name_w, hrect.height()),
        );
        let name_resp = ui.interact(
            name_rect,
            ui.make_persistent_id(("editor_name", &id)),
            if editable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let name_resp = name_resp.on_hover_text(if editable {
            "Double-click to rename"
        } else {
            "Read-only projects cannot be edited."
        });
        if editable && name_resp.double_clicked() {
            start_el_rename(b, &id);
        }
        let edit_rect = Rect::from_center_size(
            Pos2::new(hrect.right() - 13.0, hrect.center().y),
            Vec2::splat(26.0),
        );
        let edit_resp = ui.interact(
            edit_rect,
            ui.make_persistent_id(("editor_rename_btn", &id)),
            if editable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let edit_hover = editable && edit_resp.hovered();
        if edit_hover {
            painter.rect_filled(edit_rect, CornerRadius::same(6), theme::CARD);
        }
        theme::paint_icon(
            &painter,
            Rect::from_center_size(edit_rect.center(), Vec2::splat(13.0)),
            Icon::Edit,
            if !editable {
                theme::FAINT
            } else if edit_hover {
                theme::TEXT
            } else {
                theme::MUTED
            },
        );
        if edit_hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let edit_resp = edit_resp.on_hover_text(if editable {
            "Rename element"
        } else {
            "Read-only projects cannot be edited."
        });
        if edit_resp.clicked() && editable {
            start_el_rename(b, &id);
        }
    }
    if let Some(err) = b.el_rename_error.clone() {
        error_note(ui, &err);
    }
    ui.add_space(2.0);

    ui.add_enabled_ui(editable, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);

        // -- position & size ------------------------------------------------
        theme::caption(ui, "POSITION & SIZE");
        let (bw, bh) = geom
            .as_ref()
            .map(|g| (g.bounds.2, g.bounds.3))
            .unwrap_or((CANVAS_W, CANVAS_H));
        let max_x = (CANVAS_W as i32 - bw as i32).max(0);
        let max_y = (CANVAS_H as i32 - bh as i32).max(0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let idc = id.clone();
            let mut x = el.x.clamp(0, max_x);
            let rx = ui.add(
                DragValue::new(&mut x)
                    .range(0..=max_x)
                    .speed(0.5)
                    .prefix("X "),
            );
            if rx.drag_started() {
                b.begin_tx();
            }
            if rx.changed() {
                let nx = x.clamp(0, max_x);
                let idc = idc.clone();
                b.edit_live(|p| {
                    if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                        e.x = nx;
                    }
                });
            }
            if rx.drag_stopped() {
                b.commit_tx();
            }
            let _ = rx.on_hover_text(format!(
                "Left edge in canvas pixels (0–{max_x}); the box stays inside 240 px."
            ));

            let mut y = el.y.clamp(0, max_y);
            let ry = ui.add(
                DragValue::new(&mut y)
                    .range(0..=max_y)
                    .speed(0.5)
                    .prefix("Y "),
            );
            if ry.drag_started() {
                b.begin_tx();
            }
            if ry.changed() {
                let ny = y.clamp(0, max_y);
                b.edit_live(|p| {
                    if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                        e.y = ny;
                    }
                });
            }
            if ry.drag_stopped() {
                b.commit_tx();
            }
            let _ = ry.on_hover_text(format!(
                "Top edge in canvas pixels (0–{max_y}); the box stays inside 296 px."
            ));
        });

        // Font size
        ui.horizontal(|ui| {
            ui.add(Label::new(
                RichText::new("Font size")
                    .font(theme::font(12.5))
                    .color(theme::MUTED),
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut size = el.style.size_px.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
                let r = ui.add(
                    DragValue::new(&mut size)
                        .range(MIN_FONT_SIZE..=MAX_FONT_SIZE)
                        .speed(0.5)
                        .suffix(" px"),
                );
                if r.drag_started() {
                    b.begin_tx();
                }
                if r.changed() {
                    let ns = size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
                    let idc = id.clone();
                    b.edit_live(|p| {
                        if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                            e.style.size_px = ns;
                        }
                    });
                    b.el_fit_error = None;
                }
                if r.drag_stopped() {
                    b.commit_tx();
                }
                let _ = r.on_hover_text("Font size in pixels (8–240). Larger sizes are allowed but may overflow the canvas. Use Fit to canvas.");
            });
        });

        // Measured box readout
        match &geom {
            Some(g) => {
                let (bx, by, mw, mh) = g.bounds;
                let (line, col) = if g.fits {
                    (
                        format!("Box {mw} × {mh} px at ({bx}, {by}) · fits on canvas"),
                        theme::FAINT,
                    )
                } else {
                    (
                        format!("Box {mw} × {mh} px at ({bx}, {by}) · does not fit on canvas"),
                        theme::WARN,
                    )
                };
                ui.add(
                    Label::new(RichText::new(line).font(theme::font(11.0)).color(col)).wrap(),
                );
            }
            None => {
                ui.add(
                    Label::new(
                        RichText::new("The element's geometry could not be measured with the current font.")
                            .font(theme::font(11.0))
                            .color(theme::WARN),
                    )
                    .wrap(),
                );
            }
        }

        // Fit to canvas
        ui.horizontal(|ui| {
            let fit = theme::button(ui, Some(Icon::Fit), "Fit to canvas", BtnKind::Secondary);
            if fit
                .on_hover_text("Pick the largest integer font size up to the current one that fits inside 240 × 296 with the current layout and gaps.")
                .clicked()
            {
                match b.fit_element_to_canvas(&id) {
                    Ok(_) => b.el_fit_error = None,
                    Err(msg) => b.el_fit_error = Some(msg),
                }
            }
        });
        if let Some(msg) = b.el_fit_error.clone() {
            error_note(ui, &msg);
        }

        // -- layout (digital time) -------------------------------------------
        if is_time {
            ui.add_space(3.0);
            theme::caption(ui, "LAYOUT");
            let layout = spec.layout;
            let idx = if layout == TimeLayout::Stacked { 1 } else { 0 };
            if let Some(i) = segmented(
                ui,
                "el_layout_seg",
                &["Single row (HH MM)", "Stacked (HH over MM)"],
                &[
                    "Hours and minutes side by side on one row.",
                    "Hours above minutes on two rows.",
                ],
                idx,
            ) {
                let lay = if i == 0 {
                    TimeLayout::Row
                } else {
                    TimeLayout::Stacked
                };
                b.set_layout(&id, lay);
                b.el_fit_error = None;
            }

            // Digit gap
            ui.horizontal(|ui| {
                ui.add(Label::new(
                    RichText::new("Digit gap")
                        .font(theme::font(12.5))
                        .color(theme::MUTED),
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut dg = spec.digit_gap.min(40);
                    let r = ui.add(
                        DragValue::new(&mut dg)
                            .range(0..=40)
                            .speed(0.25)
                            .suffix(" px"),
                    );
                    if r.drag_started() {
                        b.begin_tx();
                    }
                    if r.changed() {
                        let v = dg.clamp(0, 40);
                        b.set_gaps(&id, Some(v), None);
                        b.el_fit_error = None;
                    }
                    if r.drag_stopped() {
                        b.commit_tx();
                    }
                    let _ = r.on_hover_text("Gap between the two digits of each pair (0–40 px).");
                });
            });

            // Colon gap
            let colon_tip = if layout == TimeLayout::Stacked {
                "Vertical gap between the hour row and the minute row (0–40 px)."
            } else {
                "Horizontal gap between the hours and the minutes (0–40 px)."
            };
            ui.horizontal(|ui| {
                ui.add(Label::new(
                    RichText::new("Colon gap")
                        .font(theme::font(12.5))
                        .color(theme::MUTED),
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut cg = spec.colon_gap.min(40);
                    let r = ui.add(
                        DragValue::new(&mut cg)
                            .range(0..=40)
                            .speed(0.25)
                            .suffix(" px"),
                    );
                    if r.drag_started() {
                        b.begin_tx();
                    }
                    if r.changed() {
                        let v = cg.clamp(0, 40);
                        b.set_gaps(&id, None, Some(v));
                        b.el_fit_error = None;
                    }
                    if r.drag_stopped() {
                        b.commit_tx();
                    }
                    let _ = r.on_hover_text(colon_tip);
                });
            });

            hint_note(
                ui,
                "Colon is not part of the clock element. Add it to the background artwork.",
            );
        }

        // -- appearance --------------------------------------------------------
        ui.add_space(3.0);
        theme::caption(ui, "APPEARANCE");

        // Font
        let face_font_name = b
            .fonts
            .get(&b.project.fonts.face_font)
            .map(|f| f.name.clone())
            .unwrap_or_else(|| "Google Sans Bold".to_string());
        let font_label = match &el.style.font {
            None => "Use face font".to_string(),
            Some(fid) => b
                .fonts
                .get(fid)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| "Use face font".to_string()),
        };
        let font_name = match &el.style.font {
            None => face_font_name.clone(),
            Some(fid) => b
                .fonts
                .get(fid)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| face_font_name.clone()),
        };
        let width = ui.available_width();
        let pick = {
            let face_font = b
                .fonts
                .get(&b.project.fonts.face_font)
                .unwrap_or_else(|| b.fonts.default_face_font());
            font_picker(
                ui,
                "el_font_combo",
                &b.fonts,
                face_font,
                &font_label,
                el.style.font.as_deref(),
                true,
                true,
                width,
            )
        };
        match pick {
            FontPick::UseFace => {
                let idc = id.clone();
                b.edit(|p| {
                    if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                        e.style.font = None;
                    }
                });
            }
            FontPick::Font(fid) => {
                let idc = id.clone();
                b.edit(|p| {
                    if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                        e.style.font = Some(fid);
                    }
                });
            }
            FontPick::AddFont => {
                fx.import_font = true;
            }
            FontPick::Unchanged => {}
        }
        match &el.style.font {
            None => {
                ui.add(Label::new(
                    RichText::new(format!("Follows the face font ({font_name}). Change it in Fonts."))
                        .font(theme::font(11.0))
                        .color(theme::FAINT),
                ).wrap());
            }
            Some(_) => {
                ui.add(Label::new(
                    RichText::new(format!("Overrides the face font with {font_name}."))
                        .font(theme::font(11.0))
                        .color(theme::FAINT),
                ).wrap());
            }
        }

        // Colour
        theme::caption(ui, "COLOUR");
        let mut hex_now = el.style.colour.clone();
        let mut rgb = platform::parse_hex_rgb(&hex_now).unwrap_or([255, 255, 255]);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let sw = ui.color_edit_button_srgb(&mut rgb);
            let sw = sw.on_hover_text("Pick the digit colour");
            if sw.changed() {
                hex_now = platform::format_hex_rgb(rgb);
                b.el_hex = None;
                let h = hex_now.clone();
                let idc = id.clone();
                b.edit(|p| {
                    if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                        e.style.colour = h;
                    }
                });
            }
            if let Some(new_hex) = hex_field(ui, &mut b.el_hex, "el_hex_field", &hex_now, 92.0) {
                if new_hex != hex_now {
                    hex_now = new_hex.clone();
                    let idc = id.clone();
                    b.edit(|p| {
                        if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                            e.style.colour = new_hex;
                        }
                    });
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(c) = Rgb565::from_hex(&hex_now) {
                    let label = ui.add(
                        Label::new(
                            RichText::new(format!("Stored {}", c.to_hex()))
                                .font(theme::font(11.0))
                                .color(theme::FAINT),
                        )
                        .truncate(),
                    );
                    let _ = label.on_hover_text(format!(
                        "RGB565 0x{:04X}: the colour stored in the pack (5/6/5 bits).",
                        c.0
                    ));
                }
            });
        });
        hex_error_note(ui, &b.el_hex);

        // -- arrange -----------------------------------------------------------
        ui.add_space(3.0);
        theme::caption(ui, "ARRANGE");
        let can_up = pos + 1 < n_elems;
        let can_down = pos > 0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);
            let up = ui
                .add_enabled_ui(can_up, |ui| {
                    theme::button(ui, Some(Icon::ChevronUp), "Bring forward", BtnKind::Secondary)
                })
                .inner;
            let up = up
                .on_hover_text("Move one step toward the front of the layer list (Alt+↑)")
                .on_disabled_hover_text("Already at the front of the layer list");
            if up.clicked() && can_up {
                let _ = b.move_element_z(&id, true);
            }
            let down = ui
                .add_enabled_ui(can_down, |ui| {
                    theme::button(ui, Some(Icon::ChevronDown), "Send backward", BtnKind::Secondary)
                })
                .inner;
            let down = down
                .on_hover_text("Move one step toward the back of the layer list (Alt+↓)")
                .on_disabled_hover_text("Already at the back of the layer list");
            if down.clicked() && can_down {
                let _ = b.move_element_z(&id, false);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);
            let dup = theme::button(ui, Some(Icon::Copy), "Duplicate", BtnKind::Secondary);
            if dup
                .on_hover_text("Duplicate this element, offset by 8 px (Ctrl+D)")
                .clicked()
            {
                let _ = b.duplicate_element(&id);
            }
            let del = theme::button(ui, Some(Icon::Trash), "Delete", BtnKind::Danger);
            if del.on_hover_text("Delete this element (Del)").clicked() {
                b.delete_element(&id);
            }
        });
    });
}

// ---------------------------------------------------------------------------
// Fonts section
// ---------------------------------------------------------------------------

fn shorten(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn fonts_body(ui: &mut Ui, b: &mut BuilderState, fx: &mut SideEffects) {
    let editable = b.read_only.is_none();
    let face_id = b.project.fonts.face_font.clone();
    let face_name = b
        .fonts
        .get(&face_id)
        .map(|f| f.name.clone())
        .unwrap_or_else(|| "Google Sans Bold".to_string());
    let face_src = b
        .fonts
        .get(&face_id)
        .map(|f| f.source.label())
        .unwrap_or("Bundled");
    let width = ui.available_width();

    // Face font dropdown
    theme::caption(ui, "FACE FONT");
    let pick = ui
        .add_enabled_ui(editable, |ui| {
            let face_font = b
                .fonts
                .get(&face_id)
                .unwrap_or_else(|| b.fonts.default_face_font());
            font_picker(
                ui,
                "face_font_combo",
                &b.fonts,
                face_font,
                &format!("{face_name} · {face_src}"),
                Some(face_id.as_str()),
                false,
                editable,
                width,
            )
        })
        .inner;
    match pick {
        FontPick::Font(id) => {
            if editable {
                fx.set_face_font = Some(id);
            }
        }
        FontPick::AddFont if editable => {
            fx.import_font = true;
        }
        _ => {}
    }

    // Specimen card: "10:09" in the actual face font
    egui::Frame::new()
        .fill(theme::INSET)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 10))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                if let Some(f) = b.fonts.get(&face_id) {
                    let _ = font_preview(ui, f, 32.0, theme::TEXT);
                }
                ui.add_space(4.0);
                ui.add(Label::new(
                    RichText::new(&face_name)
                        .font(theme::font_w(12.5, Weight::Medium))
                        .color(theme::TEXT),
                ));
                ui.add(Label::new(
                    RichText::new(format!("{face_src} · preview at 10:09"))
                        .font(theme::font(11.0))
                        .color(theme::FAINT),
                ));
            });
        });

    // Add font
    ui.horizontal(|ui| {
        ui.add_enabled_ui(editable, |ui| {
            let add = theme::button(ui, Some(Icon::Plus), "Add font…", BtnKind::Secondary);
            if add
                .on_hover_text("Import a .ttf, .otf or .ttc font (first face) into this project. It must be parseable and contain digits 0–9.")
                .clicked()
            {
                fx.import_font = true;
            }
        });
    });
    if let Some(err) = b.font_error.clone() {
        error_note(ui, &format!("Font rejected: {err}"));
    }

    // Imported fonts
    let imported: Vec<FontInfo> = b.fonts.imported().cloned().collect();
    if !imported.is_empty() {
        ui.add_space(3.0);
        theme::caption(ui, "IMPORTED FONTS");
        for f in &imported {
            let face_uses = b.project.fonts.face_font == f.id;
            let el_uses = b
                .project
                .elements
                .iter()
                .filter(|e| e.style.font.as_deref() == Some(f.id.as_str()))
                .count();
            let plural = if el_uses == 1 { "" } else { "s" };
            let usage = if face_uses && el_uses > 0 {
                format!("Face font · used by {el_uses} element{plural}")
            } else if face_uses {
                "Face font".to_string()
            } else if el_uses > 0 {
                format!("Used by {el_uses} element{plural}")
            } else {
                "Not used".to_string()
            };
            let in_use = face_uses || el_uses > 0;
            let mut remove_clicked = false;
            egui::Frame::new()
                .fill(theme::CARD)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(8, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let _ = font_preview(ui, f, 18.0, theme::TEXT);
                        ui.add(Label::new(
                            RichText::new(shorten(&f.name, 22))
                                .font(theme::font_w(12.0, Weight::Medium))
                                .color(theme::TEXT),
                        ));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_enabled_ui(editable, |ui| {
                                let tip = if in_use {
                                    "Remove font from this project. Elements using it fall back to Google Sans Bold."
                                } else {
                                    "Remove font from this project"
                                };
                                let btn = theme::icon_button(ui, Icon::Trash, 26.0, tip);
                                if btn.clicked() {
                                    remove_clicked = true;
                                }
                            });
                            ui.add(Label::new(
                                RichText::new(usage)
                                    .font(theme::font(10.5))
                                    .color(if in_use { theme::MUTED } else { theme::FAINT }),
                            ).truncate());
                        });
                    });
                });
            if remove_clicked {
                fx.remove_font = Some(f.id.clone());
            }
        }
    }

    // Element font summary
    ui.add_space(3.0);
    theme::caption(ui, "ELEMENT FONTS");
    if b.project.elements.is_empty() {
        hint_note(
            ui,
            "No elements yet. Add a Time element from the Elements section.",
        );
    } else {
        egui::Frame::new()
            .fill(theme::INSET)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(9, 8))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
                for el in &b.project.elements {
                    let (font_name, inherited) = match &el.style.font {
                        None => (face_name.clone(), true),
                        Some(fid) => (
                            b.fonts
                                .get(fid)
                                .map(|f| f.name.clone())
                                .unwrap_or_else(|| "Missing font (uses face font)".to_string()),
                            false,
                        ),
                    };
                    let text = format!("{} · {}", el.name, font_name);
                    let tip = if inherited {
                        "Uses the face font"
                    } else {
                        "Overrides the face font"
                    };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let _ = theme::badge(
                            ui,
                            if inherited { "face font" } else { "override" },
                            if inherited {
                                theme::MUTED
                            } else {
                                theme::ACCENT
                            },
                            if inherited {
                                theme::CARD
                            } else {
                                theme::ACCENT_SOFT
                            },
                        );
                        theme::icon_widget(
                            ui,
                            Icon::Clock,
                            13.0,
                            if inherited {
                                theme::FAINT
                            } else {
                                theme::ACCENT
                            },
                        );
                        let _ = ui
                            .add(
                                Label::new(
                                    RichText::new(text)
                                        .font(theme::font(11.5))
                                        .color(if inherited { theme::MUTED } else { theme::TEXT }),
                                )
                                .truncate(),
                            )
                            .on_hover_text(tip);
                    });
                }
            });
    }

    hint_note(
        ui,
        "Font size is set per element. Select an element on the canvas or in the Elements section. Imported fonts are your responsibility to license.",
    );
}
