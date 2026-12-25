//! Project document model with tolerant loading, unknown-field preservation
//! and normalisation.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::background::FitMode;
use crate::pixel::canonical_hex;
use crate::text::{BUILTIN_BOLD, is_bundled_font};
use crate::{CANVAS_H, CANVAS_W};

pub const SCHEMA_VERSION: u32 = 1;
pub const WATCH_FACE_TYPE: &str = "jieli_0x23_kronos3_pro";
pub const DEFAULT_PREVIEW_TIME: &str = "10:09";
pub const DEFAULT_PROJECT_NAME: &str = "Untitled face";
pub const KIND_DIGITAL_TIME: &str = "digital_time";
pub const DEFAULT_ELEMENT_COLOUR: &str = "#FFFFFF";
pub const DEFAULT_ELEMENT_SIZE: u32 = 92;
pub const DEFAULT_DIGIT_GAP: u32 = 6;
pub const DEFAULT_COLON_GAP: u32 = 22;
pub const MIN_FONT_SIZE: u32 = 8;
pub const MAX_FONT_SIZE: u32 = 240;
pub const MAX_GAP: u32 = 96;
pub const MAX_BLUR: f64 = 32.0;
pub const MAX_DARKEN: f64 = 0.9;

fn empty_map() -> Map<String, Value> {
    Map::new()
}

/// `2026-12-24T10:42:11Z`-style UTC timestamp.
pub fn now_utc_iso() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// A new UUIDv4 string for project / element ids.
pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Parse `HH:MM` (24-hour). Also accepts `H:MM`.
pub fn parse_preview_time(s: &str) -> Option<(u8, u8)> {
    let (h, m) = s.trim().split_once(':')?;
    if h.is_empty()
        || h.len() > 2
        || m.len() != 2
        || !h.bytes().all(|b| b.is_ascii_digit())
        || !m.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let hh: u8 = h.parse().ok()?;
    let mm: u8 = m.parse().ok()?;
    if hh > 23 || mm > 59 {
        return None;
    }
    Some((hh, mm))
}

pub fn format_preview_time(h: u8, m: u8) -> String {
    format!("{:02}:{:02}", h.min(23), m.min(59))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CanvasSize {
    #[serde(default = "default_canvas_w")]
    pub width: u32,
    #[serde(default = "default_canvas_h")]
    pub height: u32,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn default_canvas_w() -> u32 {
    CANVAS_W
}
fn default_canvas_h() -> u32 {
    CANVAS_H
}

impl Default for CanvasSize {
    fn default() -> Self {
        Self {
            width: CANVAS_W,
            height: CANVAS_H,
            extra: empty_map(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Focal {
    #[serde(default = "default_half")]
    pub x: f64,
    #[serde(default = "default_half")]
    pub y: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn default_half() -> f64 {
    0.5
}

impl Default for Focal {
    fn default() -> Self {
        Self {
            x: 0.5,
            y: 0.5,
            extra: empty_map(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundSettings {
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub fit: FitMode,
    #[serde(default)]
    pub focal: Focal,
    #[serde(default)]
    pub blur_sigma: f64,
    #[serde(default)]
    pub darken: f64,
    #[serde(default = "default_colours")]
    pub colours: u8,
    /// Floyd–Steinberg error-diffusion dithering. Off by default.
    #[serde(default)]
    pub dither: bool,
    #[serde(default = "default_fallback_colour")]
    pub fallback_colour: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn default_colours() -> u8 {
    24
}

fn default_fallback_colour() -> String {
    "#000000".to_string()
}

impl Default for BackgroundSettings {
    fn default() -> Self {
        Self {
            image: None,
            fit: FitMode::Cover,
            focal: Focal::default(),
            blur_sigma: 0.0,
            darken: 0.0,
            colours: 24,
            dither: false,
            fallback_colour: "#000000".to_string(),
            extra: empty_map(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomFont {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FontsSettings {
    #[serde(default = "default_face_font")]
    pub face_font: String,
    #[serde(default)]
    pub custom: Vec<CustomFont>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn default_face_font() -> String {
    BUILTIN_BOLD.to_string()
}

impl Default for FontsSettings {
    fn default() -> Self {
        Self {
            face_font: default_face_font(),
            custom: Vec::new(),
            extra: empty_map(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElementStyle {
    /// `None` = use the face font.
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default = "default_element_size")]
    pub size_px: u32,
    #[serde(default = "default_element_colour")]
    pub colour: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn default_element_size() -> u32 {
    DEFAULT_ELEMENT_SIZE
}
fn default_element_colour() -> String {
    DEFAULT_ELEMENT_COLOUR.to_string()
}

impl Default for ElementStyle {
    fn default() -> Self {
        Self {
            font: None,
            size_px: DEFAULT_ELEMENT_SIZE,
            colour: DEFAULT_ELEMENT_COLOUR.to_string(),
            extra: empty_map(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TimeLayout {
    #[default]
    Row,
    Stacked,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimeSpec {
    #[serde(default)]
    pub layout: TimeLayout,
    #[serde(default = "default_digit_gap")]
    pub digit_gap: u32,
    #[serde(default = "default_colon_gap")]
    pub colon_gap: u32,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn default_digit_gap() -> u32 {
    DEFAULT_DIGIT_GAP
}
fn default_colon_gap() -> u32 {
    DEFAULT_COLON_GAP
}

impl Default for TimeSpec {
    fn default() -> Self {
        Self {
            layout: TimeLayout::Row,
            digit_gap: DEFAULT_DIGIT_GAP,
            colon_gap: DEFAULT_COLON_GAP,
            extra: empty_map(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub style: ElementStyle,
    #[serde(default)]
    pub time: Option<TimeSpec>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Element {
    /// A default digital-time element (before size/position fitting).
    pub fn new_digital_time(name: impl Into<String>) -> Self {
        Self {
            id: new_id(),
            kind: KIND_DIGITAL_TIME.to_string(),
            name: name.into(),
            x: 0,
            y: 0,
            style: ElementStyle::default(),
            time: Some(TimeSpec::default()),
            extra: empty_map(),
        }
    }

    pub fn is_digital_time(&self) -> bool {
        self.kind == KIND_DIGITAL_TIME
    }

    pub fn time_spec(&self) -> TimeSpec {
        self.time.clone().unwrap_or_default()
    }
}

/// Why a project cannot be edited/exported in this build, if anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Compatibility {
    Supported,
    /// Opened read-only with a warning; export is blocked.
    ReadOnly(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub id: String,
    #[serde(default = "default_project_name")]
    pub name: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default = "default_watch_face_type")]
    pub watch_face_type: String,
    #[serde(default)]
    pub canvas: CanvasSize,
    #[serde(default = "default_preview_time")]
    pub preview_time: String,
    #[serde(default)]
    pub background: BackgroundSettings,
    #[serde(default)]
    pub fonts: FontsSettings,
    #[serde(default)]
    pub elements: Vec<Element>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn default_schema_version() -> u32 {
    SCHEMA_VERSION
}
fn default_project_name() -> String {
    DEFAULT_PROJECT_NAME.to_string()
}
fn default_watch_face_type() -> String {
    WATCH_FACE_TYPE.to_string()
}
fn default_preview_time() -> String {
    DEFAULT_PREVIEW_TIME.to_string()
}

impl Project {
    /// Create a fresh default project named `name`.
    pub fn new(name: &str) -> Self {
        let now = now_utc_iso();
        let trimmed = name.trim();
        Self {
            schema_version: SCHEMA_VERSION,
            id: new_id(),
            name: if trimmed.is_empty() {
                DEFAULT_PROJECT_NAME.to_string()
            } else {
                trimmed.to_string()
            },
            created_at: now.clone(),
            updated_at: now,
            watch_face_type: WATCH_FACE_TYPE.to_string(),
            canvas: CanvasSize::default(),
            preview_time: DEFAULT_PREVIEW_TIME.to_string(),
            background: BackgroundSettings::default(),
            fonts: FontsSettings::default(),
            elements: Vec::new(),
            extra: empty_map(),
        }
    }

    /// Whether this build can edit and export the project.
    pub fn compatibility(&self) -> Compatibility {
        if self.watch_face_type != WATCH_FACE_TYPE {
            return Compatibility::ReadOnly(format!(
                "This project uses watch-face type '{}', which this version of daWatchFace does not support. It was opened read-only; export is disabled.",
                self.watch_face_type
            ));
        }
        if self.schema_version > SCHEMA_VERSION {
            return Compatibility::ReadOnly(format!(
                "This project was made by a newer daWatchFace (schema version {}). It was opened read-only; export is disabled.",
                self.schema_version
            ));
        }
        for el in &self.elements {
            if !el.is_digital_time() {
                return Compatibility::ReadOnly(format!(
                    "This project contains an element of unsupported kind '{}'. It was opened read-only; export is disabled.",
                    el.kind
                ));
            }
        }
        Compatibility::Supported
    }

    pub fn is_supported(&self) -> bool {
        matches!(self.compatibility(), Compatibility::Supported)
    }

    /// Preview time as `(hour, minute)`, falling back to `10:09`.
    pub fn preview_time_hm(&self) -> (u8, u8) {
        parse_preview_time(&self.preview_time).unwrap_or((10, 9))
    }

    /// Parse from JSON, then normalise. Returns `(project, notices)`.
    pub fn from_json_normalised(json: &str) -> Result<(Self, Vec<String>), serde_json::Error> {
        let mut p: Project = serde_json::from_str(json)?;
        let notices = p.normalise();
        Ok((p, notices))
    }

    /// Pretty JSON with a trailing newline (stable order, 2-space indent).
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        let mut s = serde_json::to_string_pretty(self)?;
        s.push('\n');
        Ok(s)
    }

    /// Visit every custom font reference (face font or element override) and
    /// replace it using `f`; returns true if anything changed.
    pub fn remap_font_refs<F: FnMut(&str) -> String>(&mut self, mut f: F) -> bool {
        let mut changed = false;
        let new_face = f(&self.fonts.face_font);
        if new_face != self.fonts.face_font {
            self.fonts.face_font = new_face;
            changed = true;
        }
        // Element overrides only when they are not bundled fonts.
        let face = self.fonts.face_font.clone();
        for el in &mut self.elements {
            if let Some(font) = el.style.font.clone() {
                if !is_bundled_font(&font) {
                    let new_ref = f(&font);
                    if new_ref != font {
                        el.style.font = if new_ref == face || new_ref.is_empty() {
                            None
                        } else {
                            Some(new_ref)
                        };
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    fn custom_font_ids(&self) -> Vec<String> {
        self.fonts.custom.iter().map(|f| f.id.clone()).collect()
    }

    /// Repair and clamp out-of-range values, reporting every change. Never
    /// deletes elements or unknown fields.
    pub fn normalise(&mut self) -> Vec<String> {
        let mut notices: Vec<String> = Vec::new();
        let note = |notices: &mut Vec<String>, msg: String| {
            if notices.len() < 64 {
                notices.push(msg);
            }
        };

        if self.schema_version > SCHEMA_VERSION {
            note(
                &mut notices,
                format!(
                    "Project schema version {} is newer than this app ({}); opened read-only.",
                    self.schema_version, SCHEMA_VERSION
                ),
            );
        } else if self.schema_version == 0 {
            self.schema_version = SCHEMA_VERSION;
            note(
                &mut notices,
                "Project schema version was missing; treated as version 1.".to_string(),
            );
        }

        if self.id.trim().is_empty() {
            self.id = new_id();
            note(
                &mut notices,
                "Project id was missing; a new id was assigned.".to_string(),
            );
        }
        if self.name.trim().is_empty() {
            self.name = DEFAULT_PROJECT_NAME.to_string();
            note(
                &mut notices,
                "Project name was empty; reset to 'Untitled face'.".to_string(),
            );
        }
        if self.canvas.width != CANVAS_W || self.canvas.height != CANVAS_H {
            note(
                &mut notices,
                format!(
                    "Canvas was {}x{}; this watch face type is fixed at {CANVAS_W}x{CANVAS_H}.",
                    self.canvas.width, self.canvas.height
                ),
            );
            self.canvas.width = CANVAS_W;
            self.canvas.height = CANVAS_H;
        }
        if parse_preview_time(&self.preview_time).is_none() {
            note(
                &mut notices,
                format!(
                    "Preview time '{}' was invalid; reset to {DEFAULT_PREVIEW_TIME}.",
                    self.preview_time
                ),
            );
            self.preview_time = DEFAULT_PREVIEW_TIME.to_string();
        }

        // --- background ---
        {
            let bg = &mut self.background;
            if let Some(img) = &bg.image {
                if !is_safe_relative_asset_path(img) {
                    note(
                        &mut notices,
                        format!(
                            "Background path '{img}' is outside the project folder; reset to a flat colour."
                        ),
                    );
                    bg.image = None;
                }
            }
            for (name, v) in [("focal.x", &mut bg.focal.x), ("focal.y", &mut bg.focal.y)] {
                if !v.is_finite() {
                    *v = 0.5;
                    note(
                        &mut notices,
                        format!("Background {name} was not a number; reset to 0.5."),
                    );
                } else if !(0.0..=1.0).contains(&*v) {
                    *v = v.clamp(0.0, 1.0);
                    note(
                        &mut notices,
                        format!("Background {name} was clamped to 0–1."),
                    );
                }
            }
            if !bg.blur_sigma.is_finite() || !(0.0..=MAX_BLUR).contains(&bg.blur_sigma) {
                bg.blur_sigma = if bg.blur_sigma.is_finite() {
                    bg.blur_sigma.clamp(0.0, MAX_BLUR)
                } else {
                    0.0
                };
                note(
                    &mut notices,
                    format!("Background blur was clamped to 0–{MAX_BLUR} px."),
                );
            }
            if !bg.darken.is_finite() || !(0.0..=MAX_DARKEN).contains(&bg.darken) {
                bg.darken = if bg.darken.is_finite() {
                    bg.darken.clamp(0.0, MAX_DARKEN)
                } else {
                    0.0
                };
                note(
                    &mut notices,
                    format!("Background darken was clamped to 0–{MAX_DARKEN}."),
                );
            }
            if !(2..=64).contains(&bg.colours) {
                bg.colours = bg.colours.clamp(2, 64);
                note(
                    &mut notices,
                    "Background colour count was clamped to 2–64.".to_string(),
                );
            }
            match canonical_hex(&bg.fallback_colour) {
                Some(c) => bg.fallback_colour = c,
                None => {
                    note(
                        &mut notices,
                        format!(
                            "Fallback colour '{}' was invalid; reset to #000000.",
                            bg.fallback_colour
                        ),
                    );
                    bg.fallback_colour = "#000000".to_string();
                }
            }
        }

        // --- fonts ---
        {
            let mut seen_ids: Vec<String> = Vec::new();
            let mut removed: Vec<String> = Vec::new();
            for cf in &mut self.fonts.custom {
                if cf.id.trim().is_empty() {
                    cf.id = format!("font:{}", {
                        let h = if cf.sha256.is_empty() {
                            crate::fsutil::sha256_hex(cf.file.as_bytes())
                        } else {
                            cf.sha256.clone()
                        };
                        h.chars().take(12).collect::<String>()
                    });
                    note(
                        &mut notices,
                        "A custom font had no id; one was derived from its file.".to_string(),
                    );
                }
                if cf.name.trim().is_empty() {
                    cf.name = cf
                        .file
                        .rsplit(['/', '\\'])
                        .next()
                        .unwrap_or("Imported font")
                        .to_string();
                }
                if !is_safe_relative_asset_path(&cf.file) {
                    note(
                        &mut notices,
                        format!(
                            "Font '{}' has a path outside the project folder; it was ignored.",
                            cf.name
                        ),
                    );
                    removed.push(cf.id.clone());
                    continue;
                }
                if seen_ids.contains(&cf.id) {
                    note(
                        &mut notices,
                        format!("Duplicate custom font id '{}' was ignored.", cf.id),
                    );
                    removed.push(cf.id.clone());
                    continue;
                }
                seen_ids.push(cf.id.clone());
            }
            if !removed.is_empty() {
                self.fonts.custom.retain(|c| !removed.contains(&c.id));
            }
            let ids = self.custom_font_ids();
            if !is_bundled_font(&self.fonts.face_font) && !ids.contains(&self.fonts.face_font) {
                note(
                    &mut notices,
                    format!(
                        "Face font '{}' is not available; reset to Google Sans Bold.",
                        self.fonts.face_font
                    ),
                );
                self.fonts.face_font = BUILTIN_BOLD.to_string();
            }
        }

        // --- elements ---
        {
            let custom_ids = self.custom_font_ids();
            let face = self.fonts.face_font.clone();
            let mut seen_ids: Vec<String> = Vec::new();
            let mut edits: Vec<String> = Vec::new();
            for (i, el) in self.elements.iter_mut().enumerate() {
                if el.id.trim().is_empty() || seen_ids.contains(&el.id) {
                    let old = el.id.clone();
                    el.id = new_id();
                    edits.push(format!(
                        "Element {} had a duplicate or missing id ({old}); a new id was assigned.",
                        i + 1
                    ));
                }
                seen_ids.push(el.id.clone());

                if el.kind == KIND_DIGITAL_TIME {
                    if el.name.trim().is_empty() {
                        el.name = "Time".to_string();
                        edits.push(format!("Element {} had no name; set to 'Time'.", i + 1));
                    }
                    if el.time.is_none() {
                        el.time = Some(TimeSpec::default());
                        edits.push(format!(
                            "Element '{}' had no time settings; defaults were applied.",
                            el.name
                        ));
                    }
                    let t = el.time.as_mut().unwrap();
                    if t.digit_gap > MAX_GAP {
                        t.digit_gap = MAX_GAP;
                        edits.push(format!(
                            "Element '{}': digit gap clamped to {MAX_GAP} px.",
                            el.name
                        ));
                    }
                    if t.colon_gap > MAX_GAP {
                        t.colon_gap = MAX_GAP;
                        edits.push(format!(
                            "Element '{}': colon gap clamped to {MAX_GAP} px.",
                            el.name
                        ));
                    }
                    if !(MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&el.style.size_px) {
                        el.style.size_px = el.style.size_px.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
                        edits.push(format!(
                            "Element '{}': font size clamped to {MIN_FONT_SIZE}–{MAX_FONT_SIZE} px.",
                            el.name
                        ));
                    }
                    match canonical_hex(&el.style.colour) {
                        Some(c) => el.style.colour = c,
                        None => {
                            edits.push(format!(
                                "Element '{}': colour '{}' was invalid; reset to {DEFAULT_ELEMENT_COLOUR}.",
                                el.name, el.style.colour
                            ));
                            el.style.colour = DEFAULT_ELEMENT_COLOUR.to_string();
                        }
                    }
                    if let Some(font) = el.style.font.clone() {
                        if font == face || (!is_bundled_font(&font) && !custom_ids.contains(&font))
                        {
                            el.style.font = None;
                            if !is_bundled_font(&font) {
                                edits.push(format!(
                                    "Element '{}': font override '{font}' is not available; using the face font.",
                                    el.name
                                ));
                            }
                        }
                    }
                    let ox = el.x;
                    let oy = el.y;
                    el.x = el.x.clamp(0, CANVAS_W as i32 - 1);
                    el.y = el.y.clamp(0, CANVAS_H as i32 - 1);
                    if el.x != ox || el.y != oy {
                        edits.push(format!(
                            "Element '{}': position ({ox},{oy}) was clamped onto the canvas.",
                            el.name
                        ));
                    }
                }
            }
            notices.extend(edits);
        }

        notices
    }

    /// Base name for exported files (sanitised, without extension).
    pub fn sanitised_base_name(&self) -> String {
        let base = crate::fsutil::sanitise_file_name(&self.name, "watchface");
        // Keep it reasonable on Windows.
        let trimmed: String = base.chars().take(80).collect();
        if trimmed.is_empty() {
            "watchface".to_string()
        } else {
            trimmed
        }
    }
}

/// True for a non-empty relative path with no `..`, root, or drive prefix.
pub fn is_safe_relative_asset_path(path: &str) -> bool {
    if path.trim().is_empty() {
        return false;
    }
    let p = std::path::Path::new(path);
    if p.is_absolute() {
        return false;
    }
    for comp in p.components() {
        match comp {
            std::path::Component::Normal(_) => {}
            _ => return false,
        }
    }
    // Reject backslashes on non-Windows style oddities and colon drive letters.
    !(path.contains(':') || path.starts_with('/') || path.starts_with('\\'))
}
