//! Visual language for daWatchFace: palette, typography, vector icons and
//! reusable painted controls. Everything here is drawn in code; no external
//! icon font or image is required.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Label, Margin, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2,
};

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

// Material You light scheme (fixed blue seed: cool blue-grey neutral surfaces
// with a Google-blue primary). Roles follow the Material 3 naming where
// practical.
pub const BG: Color32 = Color32::from_rgb(0xF1, 0xF4, 0xFA);
pub const TOPBAR: Color32 = Color32::from_rgb(0xF9, 0xF9, 0xFF);
pub const PANEL: Color32 = Color32::from_rgb(0xF9, 0xF9, 0xFF);
pub const CARD: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const CARD_HOVER: Color32 = Color32::from_rgb(0xEA, 0xEF, 0xF7);
pub const INSET: Color32 = Color32::from_rgb(0xE4, 0xE9, 0xF1);
pub const BORDER: Color32 = Color32::from_rgb(0xC4, 0xC8, 0xD1);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x73, 0x77, 0x7F);
pub const TEXT: Color32 = Color32::from_rgb(0x19, 0x1C, 0x20);
pub const MUTED: Color32 = Color32::from_rgb(0x44, 0x47, 0x4E);
pub const FAINT: Color32 = Color32::from_rgb(0x73, 0x77, 0x7F);
pub const ACCENT: Color32 = Color32::from_rgb(0x0B, 0x57, 0xD0);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x2A, 0x6B, 0xE0);
pub const ACCENT_ACTIVE: Color32 = Color32::from_rgb(0x08, 0x42, 0xA0);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xD3, 0xE3, 0xFD);
pub const DANGER: Color32 = Color32::from_rgb(0xB3, 0x26, 0x1E);
pub const DANGER_FILL: Color32 = Color32::from_rgb(0xB3, 0x26, 0x1E);
pub const DANGER_HOVER: Color32 = Color32::from_rgb(0xC6, 0x4B, 0x43);
pub const DANGER_SOFT: Color32 = Color32::from_rgb(0xFF, 0xDA, 0xD6);
pub const WARN: Color32 = Color32::from_rgb(0x7D, 0x57, 0x00);
pub const WARN_SOFT: Color32 = Color32::from_rgb(0xFF, 0xDE, 0xA6);

/// Translucent variant of `ACCENT` for guides, hover outlines and dots.
pub fn accent_alpha(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), alpha)
}

/// Translucent variant of `DANGER` for soft error surfaces.
pub fn danger_alpha(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(DANGER.r(), DANGER.g(), DANGER.b(), alpha)
}

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------

pub const UI_REGULAR: &str = "ui-regular";
pub const UI_MEDIUM: &str = "ui-medium";
pub const UI_BOLD: &str = "ui-bold";

/// Weight family selector for the bundled UI typeface.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Regular,
    Medium,
    Bold,
}

fn family(weight: Weight) -> FontFamily {
    FontFamily::Name(
        match weight {
            Weight::Regular => UI_REGULAR,
            Weight::Medium => UI_MEDIUM,
            Weight::Bold => UI_BOLD,
        }
        .into(),
    )
}

/// A UI font id at `size` px with the given weight.
pub fn font_w(size: f32, weight: Weight) -> FontId {
    FontId::new(size, family(weight))
}

pub fn font(size: f32) -> FontId {
    font_w(size, Weight::Regular)
}

fn with_prefix(extra: &[&str], base: &[String]) -> Vec<String> {
    let mut out: Vec<String> = extra.iter().map(|s| (*s).to_string()).collect();
    for name in base {
        if !out.contains(name) {
            out.push(name.clone());
        }
    }
    out
}

/// Install fonts and the light Material You theme on the egui context. Called
/// once at start.
pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let base_prop = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    defs.font_data.insert(
        "ui-regular-data".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../assets/fonts/GoogleSans-Regular.ttf"
        ))),
    );
    defs.font_data.insert(
        "ui-medium-data".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../assets/fonts/GoogleSans-Medium.ttf"
        ))),
    );
    defs.font_data.insert(
        "ui-bold-data".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../assets/fonts/GoogleSans-Bold.ttf"
        ))),
    );

    defs.families.insert(
        FontFamily::Proportional,
        with_prefix(&["ui-regular-data"], &base_prop),
    );
    defs.families.insert(
        FontFamily::Name(UI_REGULAR.into()),
        with_prefix(&["ui-regular-data"], &base_prop),
    );
    defs.families.insert(
        FontFamily::Name(UI_MEDIUM.into()),
        with_prefix(&["ui-medium-data", "ui-regular-data"], &base_prop),
    );
    defs.families.insert(
        FontFamily::Name(UI_BOLD.into()),
        with_prefix(&["ui-bold-data", "ui-regular-data"], &base_prop),
    );
    ctx.set_fonts(defs);

    // We handle Ctrl+= / Ctrl+- / Ctrl+0 ourselves.
    ctx.options_mut(|o| o.zoom_with_keyboard = false);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, font_w(24.0, Weight::Bold)),
            (TextStyle::Body, font_w(14.0, Weight::Regular)),
            (TextStyle::Button, font_w(14.0, Weight::Medium)),
            (TextStyle::Small, font_w(12.0, Weight::Regular)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.interact_size = Vec2::new(36.0, 30.0);
        style.spacing.slider_width = 150.0;
        style.spacing.combo_width = 150.0;
        style.spacing.indent = 18.0;
        style.spacing.window_margin = Margin::same(18);
        style.animation_time = 0.14;
        style.visuals = light_visuals();
    });
}

fn light_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::light();
    v.panel_fill = PANEL;
    v.window_fill = Color32::from_rgb(0xF9, 0xF9, 0xFF);
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(20);
    v.menu_corner_radius = CornerRadius::same(12);
    v.extreme_bg_color = INSET;
    v.text_edit_bg_color = Some(INSET);
    v.faint_bg_color = Color32::from_rgb(0xEA, 0xEF, 0xF7);
    v.hyperlink_color = ACCENT;
    v.warn_fg_color = WARN;
    v.error_fg_color = DANGER;
    v.selection.bg_fill = accent_alpha(64);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.window_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(36),
    };
    v.popup_shadow = egui::Shadow {
        offset: [0, 4],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(32),
    };

    let cr = CornerRadius::same(10);
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);
    v.widgets.noninteractive.corner_radius = cr;
    v.widgets.noninteractive.expansion = 0.0;

    v.widgets.inactive.bg_fill = CARD_HOVER;
    v.widgets.inactive.weak_bg_fill = CARD_HOVER;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.corner_radius = cr;
    v.widgets.inactive.expansion = 0.0;

    v.widgets.hovered.bg_fill = Color32::from_rgb(0xE7, 0xED, 0xF6);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xE7, 0xED, 0xF6);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.corner_radius = cr;
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = Color32::from_rgb(0xDD, 0xE4, 0xEF);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0xDD, 0xE4, 0xEF);
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.active.corner_radius = cr;
    v.widgets.active.expansion = 0.0;

    v.widgets.open = v.widgets.hovered;
    v.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT);
    v
}

// ---------------------------------------------------------------------------
// Small text helpers
// ---------------------------------------------------------------------------

pub fn heading(ui: &mut Ui, text: &str) -> Response {
    ui.add(Label::new(
        RichText::new(text)
            .font(font_w(24.0, Weight::Bold))
            .color(TEXT),
    ))
}

pub fn subheading(ui: &mut Ui, text: &str) -> Response {
    ui.add(Label::new(
        RichText::new(text)
            .font(font_w(15.0, Weight::Medium))
            .color(TEXT),
    ))
}

pub fn muted(ui: &mut Ui, text: &str) -> Response {
    ui.add(Label::new(
        RichText::new(text).font(font(12.5)).color(MUTED),
    ))
}

pub fn faint(ui: &mut Ui, text: &str) -> Response {
    ui.add(Label::new(
        RichText::new(text).font(font(12.0)).color(FAINT),
    ))
}

/// Small uppercase-style field caption.
pub fn caption(ui: &mut Ui, text: &str) -> Response {
    ui.add(Label::new(
        RichText::new(text)
            .font(font_w(11.5, Weight::Medium))
            .color(MUTED),
    ))
}

/// A wrapping explanatory paragraph.
pub fn note(ui: &mut Ui, text: &str) -> Response {
    ui.add(Label::new(RichText::new(text).font(font(12.0)).color(MUTED)).wrap())
}

// ---------------------------------------------------------------------------
// Vector icons
// ---------------------------------------------------------------------------

/// Icons painted in code on a 16 × 16 logical grid.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Clock,
    Calendar,
    Weekday,
    Steps,
    Battery,
    Weather,
    Heart,
    Flame,
    Route,
    Plus,
    Minus,
    Close,
    Check,
    ChevronDown,
    ChevronRight,
    ChevronLeft,
    ChevronUp,
    Trash,
    Copy,
    Grip,
    Image,
    Palette,
    Type,
    Layers,
    Export,
    Render,
    Upload,
    Library,
    Dots,
    Folder,
    Info,
    Warning,
    Fit,
    Sparkle,
    Edit,
    Bluetooth,
    Lock,
    Watch,
}

struct Pen<'a> {
    painter: &'a egui::Painter,
    origin: Pos2,
    unit: f32,
    color: Color32,
    stroke: Stroke,
}

impl Pen<'_> {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.origin.x + x * self.unit, self.origin.y + y * self.unit)
    }

    fn line(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        if let [a, b] = v[..] {
            self.painter.line_segment([a, b], self.stroke);
        } else {
            self.painter.add(egui::Shape::line(v, self.stroke));
        }
    }

    fn closed(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.add(egui::Shape::closed_line(v, self.stroke));
    }

    fn poly(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter
            .add(egui::Shape::convex_polygon(v, self.color, Stroke::NONE));
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let rect = Rect::from_min_max(self.p(x, y), self.p(x + w, y + h));
        self.painter.rect_stroke(
            rect,
            CornerRadius::same((r * self.unit).round().max(1.0) as u8),
            self.stroke,
            StrokeKind::Middle,
        );
    }

    fn fill_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let rect = Rect::from_min_max(self.p(x, y), self.p(x + w, y + h));
        self.painter.rect_filled(
            rect,
            CornerRadius::same((r * self.unit).round().max(1.0) as u8),
            self.color,
        );
    }

    fn circle(&self, x: f32, y: f32, r: f32) {
        self.painter
            .circle_stroke(self.p(x, y), r * self.unit, self.stroke);
    }

    fn dot(&self, x: f32, y: f32, r: f32) {
        self.painter
            .circle_filled(self.p(x, y), r * self.unit, self.color);
    }
}

/// Paint `icon` inside `rect` (square) in `color`.
pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    if size <= 0.5 {
        return;
    }
    let unit = size / 16.0;
    let origin = Pos2::new(rect.center().x - 8.0 * unit, rect.center().y - 8.0 * unit);
    let sw = (unit * 1.55).max(1.15);
    let pen = Pen {
        painter,
        origin,
        unit,
        color,
        stroke: Stroke::new(sw, color),
    };
    match icon {
        Icon::Clock => {
            pen.circle(8.0, 8.0, 6.2);
            pen.line(&[(8.0, 8.0), (8.0, 4.4)]);
            pen.line(&[(8.0, 8.0), (10.8, 9.4)]);
        }
        Icon::Calendar => {
            pen.rect(2.6, 3.6, 10.8, 9.8, 1.8);
            pen.line(&[(2.6, 6.6), (13.4, 6.6)]);
            pen.line(&[(5.6, 2.2), (5.6, 4.6)]);
            pen.line(&[(10.4, 2.2), (10.4, 4.6)]);
            pen.dot(5.6, 9.4, 0.85);
            pen.dot(8.0, 9.4, 0.85);
            pen.dot(10.4, 9.4, 0.85);
        }
        Icon::Weekday => {
            pen.rect(2.6, 3.6, 10.8, 9.8, 1.8);
            pen.line(&[(2.6, 6.6), (13.4, 6.6)]);
            pen.line(&[(5.6, 2.2), (5.6, 4.6)]);
            pen.line(&[(10.4, 2.2), (10.4, 4.6)]);
            pen.fill_rect(5.0, 8.2, 6.0, 1.5, 0.6);
        }
        Icon::Steps => {
            pen.dot(5.2, 4.8, 1.6);
            pen.dot(5.6, 7.2, 1.15);
            pen.fill_rect(4.3, 8.6, 2.4, 2.9, 1.2);
            pen.dot(10.8, 6.0, 1.6);
            pen.dot(11.2, 8.4, 1.15);
            pen.fill_rect(9.9, 9.8, 2.4, 2.9, 1.2);
        }
        Icon::Battery => {
            pen.rect(1.8, 4.8, 11.4, 6.4, 1.6);
            pen.fill_rect(13.6, 6.6, 1.4, 2.8, 0.7);
            pen.fill_rect(3.2, 6.2, 6.2, 3.6, 0.7);
        }
        Icon::Weather => {
            pen.circle(8.0, 8.0, 2.9);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let (sx, sy) = (a.cos(), a.sin());
                pen.line(&[
                    (8.0 + sx * 4.6, 8.0 + sy * 4.6),
                    (8.0 + sx * 6.1, 8.0 + sy * 6.1),
                ]);
            }
        }
        Icon::Heart => {
            pen.dot(5.5, 5.7, 2.85);
            pen.dot(10.5, 5.7, 2.85);
            pen.poly(&[(2.9, 7.1), (13.1, 7.1), (8.0, 13.2)]);
        }
        Icon::Flame => {
            pen.closed(&[
                (8.4, 2.0),
                (10.6, 5.4),
                (11.4, 8.6),
                (10.2, 11.8),
                (8.0, 13.8),
                (5.6, 12.4),
                (4.4, 9.4),
                (5.6, 6.4),
                (6.8, 8.2),
                (7.4, 4.6),
            ]);
            pen.line(&[(8.0, 13.0), (7.7, 10.6), (8.8, 9.0)]);
        }
        Icon::Route => {
            pen.line(&[(3.0, 12.2), (6.2, 7.8), (9.4, 10.2), (13.0, 3.8)]);
            pen.dot(3.0, 12.2, 1.7);
            pen.dot(13.0, 3.8, 1.7);
        }
        Icon::Plus => {
            pen.line(&[(8.0, 3.4), (8.0, 12.6)]);
            pen.line(&[(3.4, 8.0), (12.6, 8.0)]);
        }
        Icon::Minus => {
            pen.line(&[(3.4, 8.0), (12.6, 8.0)]);
        }
        Icon::Close => {
            pen.line(&[(3.8, 3.8), (12.2, 12.2)]);
            pen.line(&[(12.2, 3.8), (3.8, 12.2)]);
        }
        Icon::Check => {
            pen.line(&[(3.0, 8.4), (6.5, 11.8), (13.0, 4.6)]);
        }
        Icon::ChevronDown => pen.line(&[(4.2, 6.0), (8.0, 9.8), (11.8, 6.0)]),
        Icon::ChevronRight => pen.line(&[(6.0, 4.2), (9.8, 8.0), (6.0, 11.8)]),
        Icon::ChevronLeft => pen.line(&[(10.0, 4.2), (6.2, 8.0), (10.0, 11.8)]),
        Icon::ChevronUp => pen.line(&[(4.2, 10.0), (8.0, 6.2), (11.8, 10.0)]),
        Icon::Trash => {
            pen.line(&[(2.8, 4.6), (13.2, 4.6)]);
            pen.line(&[(6.2, 4.6), (6.4, 2.8), (9.6, 2.8), (9.8, 4.6)]);
            pen.rect(4.0, 4.6, 8.0, 9.0, 1.6);
            pen.line(&[(6.6, 7.0), (6.6, 11.2)]);
            pen.line(&[(9.4, 7.0), (9.4, 11.2)]);
        }
        Icon::Copy => {
            pen.rect(5.4, 5.4, 7.8, 7.8, 1.5);
            pen.line(&[
                (3.4, 10.4),
                (3.0, 10.4),
                (3.0, 3.0),
                (10.4, 3.0),
                (10.4, 3.4),
            ]);
        }
        Icon::Grip => {
            for y in [4.2, 8.0, 11.8] {
                pen.dot(5.6, y, 1.05);
                pen.dot(10.4, y, 1.05);
            }
        }
        Icon::Image => {
            pen.rect(2.2, 3.0, 11.6, 10.0, 2.0);
            pen.dot(5.6, 6.2, 1.25);
            pen.line(&[
                (3.0, 11.6),
                (6.6, 8.0),
                (9.0, 10.2),
                (11.0, 8.4),
                (13.2, 10.6),
            ]);
        }
        Icon::Palette => {
            pen.circle(8.0, 8.0, 6.2);
            pen.dot(5.4, 5.8, 1.1);
            pen.dot(9.4, 5.0, 1.1);
            pen.dot(11.2, 8.6, 1.1);
            pen.dot(7.0, 10.4, 1.1);
        }
        Icon::Type => {
            pen.line(&[(3.4, 4.2), (12.6, 4.2)]);
            pen.line(&[(8.0, 4.2), (8.0, 12.2)]);
            pen.line(&[(5.8, 12.2), (10.2, 12.2)]);
        }
        Icon::Layers => {
            pen.closed(&[(8.0, 2.4), (13.8, 5.6), (8.0, 8.8), (2.2, 5.6)]);
            pen.line(&[(2.4, 8.6), (8.0, 11.6), (13.6, 8.6)]);
            pen.line(&[(2.4, 11.2), (8.0, 14.2), (13.6, 11.2)]);
        }
        Icon::Export => {
            pen.line(&[(3.0, 9.6), (3.0, 13.0), (13.0, 13.0), (13.0, 9.6)]);
            pen.line(&[(8.0, 2.4), (8.0, 10.2)]);
            pen.line(&[(5.2, 7.4), (8.0, 10.2), (10.8, 7.4)]);
        }
        Icon::Render => {
            pen.rect(2.2, 3.4, 11.6, 9.4, 2.0);
            pen.dot(5.4, 6.4, 1.2);
            pen.line(&[
                (3.0, 11.6),
                (6.4, 8.2),
                (8.8, 10.2),
                (10.8, 8.6),
                (13.2, 10.8),
            ]);
        }
        Icon::Upload => {
            pen.line(&[(3.0, 9.6), (3.0, 13.0), (13.0, 13.0), (13.0, 9.6)]);
            pen.line(&[(8.0, 10.6), (8.0, 2.8)]);
            pen.line(&[(5.2, 5.6), (8.0, 2.8), (10.8, 5.6)]);
        }
        Icon::Library => {
            pen.rect(2.4, 2.4, 4.6, 4.6, 1.2);
            pen.rect(9.0, 2.4, 4.6, 4.6, 1.2);
            pen.rect(2.4, 9.0, 4.6, 4.6, 1.2);
            pen.rect(9.0, 9.0, 4.6, 4.6, 1.2);
        }
        Icon::Dots => {
            pen.dot(3.4, 8.0, 1.35);
            pen.dot(8.0, 8.0, 1.35);
            pen.dot(12.6, 8.0, 1.35);
        }
        Icon::Folder => {
            pen.closed(&[
                (2.0, 4.4),
                (6.2, 4.4),
                (7.5, 5.8),
                (14.0, 5.8),
                (14.0, 12.8),
                (2.0, 12.8),
            ]);
        }
        Icon::Info => {
            pen.circle(8.0, 8.0, 6.2);
            pen.dot(8.0, 5.1, 0.95);
            pen.line(&[(8.0, 7.6), (8.0, 11.4)]);
        }
        Icon::Warning => {
            pen.closed(&[(8.0, 2.2), (14.4, 13.2), (1.6, 13.2)]);
            pen.line(&[(8.0, 6.2), (8.0, 9.8)]);
            pen.dot(8.0, 11.6, 0.9);
        }
        Icon::Fit => {
            pen.line(&[(2.8, 6.0), (2.8, 2.8), (6.0, 2.8)]);
            pen.line(&[(10.0, 2.8), (13.2, 2.8), (13.2, 6.0)]);
            pen.line(&[(13.2, 10.0), (13.2, 13.2), (10.0, 13.2)]);
            pen.line(&[(6.0, 13.2), (2.8, 13.2), (2.8, 10.0)]);
        }
        Icon::Sparkle => {
            pen.poly(&[
                (8.0, 1.6),
                (9.5, 6.5),
                (14.4, 8.0),
                (9.5, 9.5),
                (8.0, 14.4),
                (6.5, 9.5),
                (1.6, 8.0),
                (6.5, 6.5),
            ]);
            pen.dot(12.8, 3.0, 1.05);
            pen.dot(3.2, 12.8, 0.95);
        }
        Icon::Edit => {
            pen.line(&[
                (3.0, 13.0),
                (3.6, 9.8),
                (10.4, 3.0),
                (13.0, 5.6),
                (6.2, 12.4),
                (3.0, 13.0),
            ]);
            pen.line(&[(8.8, 4.6), (11.4, 7.2)]);
        }
        Icon::Bluetooth => {
            pen.line(&[(8.0, 1.8), (8.0, 14.2)]);
            pen.line(&[(4.0, 5.4), (12.0, 11.2), (8.0, 14.2)]);
            pen.line(&[(4.0, 10.6), (12.0, 4.8), (8.0, 1.8)]);
        }
        Icon::Lock => {
            pen.rect(3.2, 7.0, 9.6, 7.0, 1.8);
            pen.line(&[(5.4, 7.0), (5.4, 5.2), (8.0, 3.4), (10.6, 5.2), (10.6, 7.0)]);
            pen.dot(8.0, 10.2, 1.0);
            pen.line(&[(8.0, 10.8), (8.0, 12.2)]);
        }
        Icon::Watch => {
            pen.rect(4.0, 4.2, 8.0, 7.8, 2.0);
            pen.line(&[(5.8, 2.2), (10.2, 2.2)]);
            pen.line(&[(5.8, 13.8), (10.2, 13.8)]);
            pen.line(&[(8.0, 6.2), (8.0, 8.4), (9.6, 9.3)]);
        }
    }
}

/// Allocate a square and paint an icon; the returned response senses hover.
pub fn icon_widget(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let col = if ui.is_enabled() { color } else { FAINT };
    paint_icon(ui.painter(), rect, icon, col);
    resp
}

/// The in-app placeholder logo: a rounded accent tile with a watch-dial monogram.
pub fn paint_logo(painter: &egui::Painter, rect: Rect) {
    let r = rect.width().min(rect.height());
    let rect = Rect::from_center_size(rect.center(), Vec2::splat(r));
    painter.rect_filled(rect, CornerRadius::same((r * 0.28).round() as u8), ACCENT);
    // Subtle inner highlight on the upper half.
    let c = rect.center();
    painter.circle_stroke(c, r * 0.29, Stroke::new((r * 0.075).max(1.5), ACCENT_TEXT));
    painter.line_segment(
        [c, Pos2::new(c.x - r * 0.02, c.y - r * 0.18)],
        Stroke::new((r * 0.07).max(1.5), ACCENT_TEXT),
    );
    painter.line_segment(
        [c, Pos2::new(c.x + r * 0.15, c.y + r * 0.07)],
        Stroke::new((r * 0.07).max(1.5), ACCENT_TEXT),
    );
    painter.circle_filled(c, (r * 0.055).max(1.2), ACCENT_TEXT);
    // Crown nub on the right.
    let nub = Rect::from_min_size(
        Pos2::new(rect.right() - r * 0.03, c.y - r * 0.07),
        Vec2::new(r * 0.10, r * 0.14),
    );
    painter.rect_filled(nub, CornerRadius::same((r * 0.04) as u8), ACCENT_TEXT);
}

/// Rasterise the logo above into an RGBA window/taskbar icon (`size` x `size`).
///
/// Painted with 4x4 supersampling so the rounded tile, dial ring and crown
/// nub stay smooth when the OS scales the icon down to 16 / 32 / 48 px.
pub fn app_icon(size: u32) -> egui::IconData {
    let n = size.clamp(32, 1024) as usize;
    let mut rgba = vec![0u8; n * n * 4];
    // Tile edge in pixels; leave room on the right for the crown nub (0.07).
    let w = n as f32 / 1.10;
    let left = (n as f32 - w * 1.07) * 0.5;
    let top = (n as f32 - w) * 0.5;
    let cx = left + w * 0.5;
    let cy = top + w * 0.5;
    let (tr, tg, tb) = (ACCENT.r() as f32, ACCENT.g() as f32, ACCENT.b() as f32);
    let (fr, fg, fb) = (
        ACCENT_TEXT.r() as f32,
        ACCENT_TEXT.g() as f32,
        ACCENT_TEXT.b() as f32,
    );

    let sd_round_rect = |px: f32, py: f32, hx: f32, hy: f32, r: f32| -> f32 {
        let qx = px.abs() - (hx - r);
        let qy = py.abs() - (hy - r);
        let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
        outside + qx.max(qy).min(0.0) - r
    };
    let sd_segment = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| -> f32 {
        let (pax, pay) = (px - ax, py - ay);
        let (bax, bay) = (bx - ax, by - ay);
        let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
        ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
    };
    // White dial artwork in tile-width units, origin at the tile centre.
    let ring_half = 0.075 * 0.5;
    let hand_half = 0.07 * 0.5;
    let white_sdf = |x: f32, y: f32| -> f32 {
        let ring = ((x * x + y * y).sqrt() - 0.29).abs() - ring_half;
        let hand1 = sd_segment(x, y, 0.0, 0.0, -0.02, -0.18) - hand_half;
        let hand2 = sd_segment(x, y, 0.0, 0.0, 0.15, 0.07) - hand_half;
        let dot = (x * x + y * y).sqrt() - 0.055;
        let nub = sd_round_rect(x - 0.52, y, 0.05, 0.07, 0.04);
        ring.min(hand1).min(hand2).min(dot).min(nub)
    };

    const SS: usize = 4;
    const TOTAL: f32 = (SS * SS) as f32;
    for py in 0..n {
        for px in 0..n {
            let mut covered = 0u32;
            let mut white = 0u32;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    let ux = (x - cx) / w;
                    let uy = (y - cy) / w;
                    let in_tile = sd_round_rect(ux, uy, 0.5, 0.5, 0.28) <= 0.0;
                    let in_white = white_sdf(ux, uy) <= 0.0;
                    if in_white {
                        covered += 1;
                        white += 1;
                    } else if in_tile {
                        covered += 1;
                    }
                }
            }
            if covered == 0 {
                continue;
            }
            let f = covered as f32;
            let accent = f - white as f32;
            let i = (py * n + px) * 4;
            rgba[i] = ((tr * accent + fr * white as f32) / f).round() as u8;
            rgba[i + 1] = ((tg * accent + fg * white as f32) / f).round() as u8;
            rgba[i + 2] = ((tb * accent + fb * white as f32) / f).round() as u8;
            rgba[i + 3] = (f * 255.0 / TOTAL).round() as u8;
        }
    }
    egui::IconData {
        rgba,
        width: n as u32,
        height: n as u32,
    }
}

// ---------------------------------------------------------------------------
// Painted buttons
// ---------------------------------------------------------------------------

/// Visual weight of a painted button.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// Paint a button of exactly `size`, allocating that space from `ui`.
/// `text` may be empty for an icon-only button.
pub fn button_sized(
    ui: &mut Ui,
    size: Vec2,
    icon: Option<Icon>,
    text: &str,
    kind: BtnKind,
) -> Response {
    button_sized_enabled(ui, size, icon, text, kind, true)
}

/// Paint a button of exactly `size`, optionally forcing it into the disabled
/// (greyed-out, non-clickable) state while its parent UI stays enabled. A
/// disabled button only senses hover so tooltips still work.
pub fn button_sized_enabled(
    ui: &mut Ui,
    size: Vec2,
    icon: Option<Icon>,
    text: &str,
    kind: BtnKind,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    paint_button_enabled(
        ui,
        rect,
        &resp,
        icon,
        text,
        kind,
        enabled && ui.is_enabled(),
    );
    resp
}

/// Auto-sized button with optional leading icon.
pub fn button(ui: &mut Ui, icon: Option<Icon>, text: &str, kind: BtnKind) -> Response {
    let font_id = font_w(13.5, Weight::Medium);
    let text_w = if text.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font_id, TEXT)
            .size()
            .x
            .ceil()
    };
    if text.is_empty() {
        return button_sized(ui, Vec2::new(32.0, 32.0), icon, "", kind);
    }
    let icon_w = if icon.is_some() { 18.0 } else { 0.0 };
    let w = (text_w + icon_w + 26.0).max(56.0);
    button_sized(ui, Vec2::new(w, 32.0), icon, text, kind)
}

/// Paint a button at `rect` without allocating layout space. `enabled` forces
/// the greyed-out, non-interactive appearance independently of the parent UI.
fn paint_button_enabled(
    ui: &Ui,
    rect: Rect,
    response: &Response,
    icon: Option<Icon>,
    text: &str,
    kind: BtnKind,
    enabled: bool,
) {
    let hovered = enabled && response.hovered();
    let active = enabled && response.is_pointer_button_down_on();
    let radius = CornerRadius::same(18);
    // Soft "elevated" shadow under filled (primary / danger) buttons.
    if matches!(kind, BtnKind::Primary | BtnKind::Danger) && enabled {
        let shadow = if kind == BtnKind::Danger {
            danger_alpha(if active { 90 } else { 64 })
        } else {
            accent_alpha(if active { 90 } else { 64 })
        };
        ui.painter()
            .rect_filled(rect.translate(Vec2::new(0.0, 1.5)), radius, shadow);
    }

    let (mut fill, mut stroke_color, mut fg) = match kind {
        BtnKind::Primary => (ACCENT, Color32::TRANSPARENT, ACCENT_TEXT),
        BtnKind::Secondary => (CARD, BORDER_STRONG, ACCENT),
        BtnKind::Ghost => (Color32::TRANSPARENT, Color32::TRANSPARENT, MUTED),
        BtnKind::Danger => (DANGER_FILL, Color32::TRANSPARENT, Color32::WHITE),
    };
    match kind {
        BtnKind::Primary => {
            if hovered {
                fill = ACCENT_HOVER;
            }
            if active {
                fill = ACCENT_ACTIVE;
            }
            if !enabled {
                fill = Color32::from_rgb(0xDC, 0xE3, 0xED);
                fg = Color32::from_rgb(0x8A, 0x90, 0x9A);
            }
        }
        BtnKind::Secondary => {
            if hovered {
                fill = ACCENT_SOFT;
                stroke_color = ACCENT;
                fg = ACCENT_ACTIVE;
            }
            if active {
                fill = Color32::from_rgb(0xBD, 0xD3, 0xFA);
            }
            if !enabled {
                fill = Color32::TRANSPARENT;
                stroke_color = BORDER;
                fg = FAINT;
            }
        }
        BtnKind::Ghost => {
            if hovered {
                fill = CARD_HOVER;
                fg = TEXT;
            }
            if active {
                fill = Color32::from_rgb(0xDD, 0xE4, 0xEF);
            }
            if !enabled {
                fg = FAINT;
            }
        }
        BtnKind::Danger => {
            if hovered {
                fill = DANGER_HOVER;
            }
            if active {
                fill = Color32::from_rgb(0x8C, 0x1D, 0x18);
            }
            if !enabled {
                fill = Color32::from_rgb(0xF3, 0xE3, 0xE1);
                fg = Color32::from_rgb(0xB5, 0xA3, 0xA1);
            }
        }
    }

    let painter = ui.painter();
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, radius, fill);
    }
    if stroke_color != Color32::TRANSPARENT {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    if response.has_focus() && enabled {
        painter.rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(20),
            Stroke::new(2.0, accent_alpha(170)),
            StrokeKind::Outside,
        );
    }

    let font_id = font_w(13.5, Weight::Medium);
    let icon_sz = 16.0;
    if let Some(ic) = icon {
        if text.is_empty() {
            let ir = Rect::from_center_size(rect.center(), Vec2::splat(icon_sz));
            paint_icon(painter, ir, ic, fg);
        } else {
            let galley = painter.layout_no_wrap(text.to_owned(), font_id.clone(), fg);
            let tw = galley.size().x;
            let total = icon_sz + 7.0 + tw;
            let start_x = rect.center().x - total / 2.0;
            let ir = Rect::from_center_size(
                Pos2::new(start_x + icon_sz / 2.0, rect.center().y),
                Vec2::splat(icon_sz),
            );
            paint_icon(painter, ir, ic, fg);
            painter.galley(
                Pos2::new(
                    start_x + icon_sz + 7.0,
                    rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                fg,
            );
        }
    } else if !text.is_empty() {
        let galley = painter.layout_no_wrap(text.to_owned(), font_id, fg);
        painter.galley(
            Pos2::new(
                rect.center().x - galley.size().x / 2.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            fg,
        );
    }
    if hovered && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
}

/// A round translucent icon button used on cards and overlays.
pub fn icon_button(ui: &mut Ui, icon: Icon, size: f32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let enabled = ui.is_enabled();
    let hovered = enabled && resp.hovered();
    let radius = CornerRadius::same((size * 0.5) as u8);
    let fill = if hovered {
        CARD_HOVER
    } else {
        Color32::TRANSPARENT
    };
    let fg = if !enabled {
        FAINT
    } else if hovered {
        TEXT
    } else {
        MUTED
    };
    let painter = ui.painter();
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, radius, fill);
    }
    if resp.has_focus() && enabled {
        painter.rect_stroke(
            rect.expand(1.5),
            CornerRadius::same((size * 0.5 + 2.0) as u8),
            Stroke::new(2.0, accent_alpha(170)),
            StrokeKind::Outside,
        );
    }
    paint_icon(
        painter,
        Rect::from_center_size(rect.center(), Vec2::splat(size * 0.5)),
        icon,
        fg,
    );
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tooltip)
}

/// A small coloured pill badge. Painted with text, no interaction.
pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let font_id = font_w(11.0, Weight::Medium);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font_id, fg);
    let size = Vec2::new(galley.size().x + 14.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    painter.galley(
        Pos2::new(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        fg,
    );
    resp
}

/// A subtle pill badge drawn at an explicit rect (for cards).
pub fn paint_badge(painter: &egui::Painter, rect: Rect, text: &str, fg: Color32, bg: Color32) {
    painter.rect_filled(rect, CornerRadius::same((rect.height() * 0.5) as u8), bg);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font_w(11.0, Weight::Medium),
        fg,
    );
}

/// A rounded Material-style modal dialog frame.
pub fn modal_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgb(0xF9, 0xF9, 0xFF))
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(24))
        .inner_margin(Margin::same(24))
        .shadow(egui::Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: Color32::from_black_alpha(56),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_icon_rasterises_the_logo() {
        let icon = app_icon(64);
        assert_eq!((icon.width, icon.height), (64, 64));
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        let px = |x: usize, y: usize| {
            let i = (y * 64 + x) * 4;
            [
                icon.rgba[i],
                icon.rgba[i + 1],
                icon.rgba[i + 2],
                icon.rgba[i + 3],
            ]
        };
        // The canvas corner stays transparent; the tile body is opaque accent.
        assert_eq!(px(0, 0)[3], 0);
        let tile = px(10, 20);
        assert_eq!(tile[3], 255);
        assert_eq!(&tile[..3], &[ACCENT.r(), ACCENT.g(), ACCENT.b()]);
        // The white dial artwork is present.
        let white = icon
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255 && p[0] > 200 && p[1] > 200 && p[2] > 200)
            .count();
        assert!(white > 20, "expected white dial pixels, got {white}");
        assert_eq!(app_icon(0).width, 32);
    }
}
