//! The core face pipeline shared by preview, validation, export, render and
//! upload.
//!
//! `compute_face` processes the background, rasterises digit tables, builds
//! the `0x23` pack, validates it by re-parsing, and derives the 240 × 296 face
//! and 140 × 163 thumbnail from the pack. When the pack cannot be built or
//! fails validation, `pack` is `None`, `issues` explains why, and the preview
//! images are composed directly so editing can continue.

use std::collections::HashMap;
use std::sync::Arc;

use image::RgbaImage;

use crate::background::{BackgroundParams, auto_fit, pixels_to_rgb, process_background};
use crate::error::{ImageError, Issue, IssueCode, PackError, TextError};
use crate::fsutil::sha256_hex;
use crate::layout::{Bitmap, FaceInput, GlyphSet, PackLayout, TimeElementDef};
use crate::pack::validate_old_v3;
use crate::pixel::{Pixel, Rgb565, canonical_hex};
use crate::project::{
    DEFAULT_COLON_GAP, DEFAULT_DIGIT_GAP, Element, KIND_DIGITAL_TIME, MAX_FONT_SIZE, MAX_GAP,
    MIN_FONT_SIZE, Project, TimeLayout, TimeSpec,
};
use crate::render::{blend_over, compose_pack, downscale_thumb, thumb_rgb_to_pixels};
use crate::text::{DigitMasks, FontInfo, FontStore, rasterise_digits};
use crate::tinyfont::tiny_digit_set;
use crate::{CANVAS_H, CANVAS_W, NUM_TABLES, THUMB_H, THUMB_W, TINY_H, TINY_W};

/// Vertical gap used when a new Time element has to fall back to the stacked
/// layout.
pub const DEFAULT_STACKED_COLON_GAP: u32 = 8;

/// Inputs to [`compute_face`].
pub struct FaceInputs<'a> {
    pub project: &'a Project,
    pub fonts: &'a FontStore,
    /// Decoded, oriented source image for `background.image`, if any.
    pub background_source: Option<&'a RgbaImage>,
    /// Preview time `(hour, minute)` in 24-hour form.
    pub preview_time: (u8, u8),
}

/// Placement of one time element's four digit cells on the canvas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementGeometry {
    pub cell_w: u16,
    pub cell_h: u16,
    /// Top-left canvas position of each digit cell (HHMM).
    pub positions: [(i32, i32); 4],
    /// Union of the four cells: `(min_x, min_y, width, height)`.
    pub bounds: (i32, i32, u32, u32),
    pub fits: bool,
}

/// Geometry and per-element info used for canvas overlays and hit-testing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementCells {
    pub element_id: String,
    pub cells: [(i32, i32); 4],
    pub cell_w: u16,
    pub cell_h: u16,
    pub bounds: (i32, i32, u32, u32),
    /// Digit table assigned to this element's style, if it got one.
    pub table_index: Option<u8>,
    pub fits: bool,
}

/// Size and structure summary for the status bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackStats {
    /// Total pack size when a pack was built, else 0.
    pub total_bytes: usize,
    pub background_bytes: usize,
    pub preview_bytes: usize,
    pub glyph_bytes: usize,
    /// Distinct (font, size, colour) styles assigned to digit tables.
    pub style_tables: usize,
    pub spare_tables: usize,
    pub element_count: usize,
    pub bg_fits: bool,
    pub bg_blob_len: Option<usize>,
}

/// Everything the UI, CLI and actions need from one pipeline run.
#[derive(Clone, Debug)]
pub struct FaceComputation {
    /// Validated old-v3 pack; `Some` only when `issues` is empty.
    pub pack: Option<Vec<u8>>,
    pub layout: Option<PackLayout>,
    pub issues: Vec<Issue>,
    /// 240 × 296 RGB8 face image (pack-derived when a pack exists).
    pub face_rgb: Vec<u8>,
    /// 140 × 163 RGB8 thumbnail stored as `cache/thumb.png`.
    pub thumb_rgb: Vec<u8>,
    /// Processed background before elements (240 × 296 RGB8 expanded RGB565).
    pub bg_preview_rgb: Vec<u8>,
    pub glyph_cells: Vec<ElementCells>,
    pub stats: PackStats,
    pub pack_sha256: Option<String>,
}

impl FaceComputation {
    /// True when the face is exportable as-is.
    pub fn is_ready(&self) -> bool {
        self.issues.is_empty() && self.pack.is_some()
    }

    pub fn pack_bytes(&self) -> Option<&[u8]> {
        self.pack.as_deref()
    }

    pub fn sha256(&self) -> Option<&str> {
        self.pack_sha256.as_deref()
    }
}

/// Compute the four cell positions and bounding box for one time element.
pub fn layout_geometry(
    x: i32,
    y: i32,
    cell_w: u16,
    cell_h: u16,
    spec: &TimeSpec,
) -> ElementGeometry {
    let w = cell_w as i32;
    let h = cell_h as i32;
    let dg = spec.digit_gap.min(MAX_GAP) as i32;
    let cg = spec.colon_gap.min(MAX_GAP) as i32;
    let positions = match spec.layout {
        TimeLayout::Row => [
            (x, y),
            (x + w + dg, y),
            (x + 2 * w + dg + cg, y),
            (x + 3 * w + 2 * dg + cg, y),
        ],
        TimeLayout::Stacked => [
            (x, y),
            (x + w + dg, y),
            (x, y + h + cg),
            (x + w + dg, y + h + cg),
        ],
    };
    let min_x = positions.iter().map(|p| p.0).min().unwrap_or(x);
    let min_y = positions.iter().map(|p| p.1).min().unwrap_or(y);
    let max_x = positions.iter().map(|p| p.0 + w).max().unwrap_or(x + w);
    let max_y = positions.iter().map(|p| p.1 + h).max().unwrap_or(y + h);
    let bw = max_x - min_x;
    let bh = max_y - min_y;
    let fits = min_x >= 0 && min_y >= 0 && max_x <= CANVAS_W as i32 && max_y <= CANVAS_H as i32;
    ElementGeometry {
        cell_w,
        cell_h,
        positions,
        bounds: (min_x, min_y, bw.max(0) as u32, bh.max(0) as u32),
        fits,
    }
}

/// The font a time element actually uses (its override, or the face font),
/// falling back to the bundled bold font when a reference is unavailable.
pub fn effective_font<'a>(project: &Project, el: &Element, fonts: &'a FontStore) -> &'a FontInfo {
    let id = el.style.font.as_deref().unwrap_or(&project.fonts.face_font);
    fonts.get(id).unwrap_or_else(|| fonts.default_face_font())
}

/// Canonical element colour, falling back to white when invalid.
pub fn element_colour(el: &Element) -> Rgb565 {
    canonical_hex(&el.style.colour)
        .and_then(|h| Rgb565::from_hex(&h))
        .unwrap_or(Rgb565::WHITE)
}

/// Measure an element's cell size, positions and bounds with the fonts
/// available. Does not check whether referenced fonts exist (falls back to
/// the bundled bold font).
pub fn measure_element_geometry(
    project: &Project,
    fonts: &FontStore,
    el: &Element,
) -> Result<ElementGeometry, TextError> {
    let font = effective_font(project, el, fonts);
    let masks = rasterise_digits(&font.bytes, el.style.size_px)?;
    Ok(layout_geometry(
        el.x,
        el.y,
        masks.w,
        masks.h,
        &el.time_spec(),
    ))
}

/// The name for a newly added Time element: "Time", "Time 2", "Time 3", …
pub fn default_time_name(project: &Project) -> String {
    let used: std::collections::HashSet<&str> =
        project.elements.iter().map(|e| e.name.as_str()).collect();
    if !used.contains("Time") {
        return "Time".to_string();
    }
    for n in 2..10_000 {
        let name = format!("Time {n}");
        if !used.contains(name.as_str()) {
            return name;
        }
    }
    "Time".to_string()
}

/// Try to read the background source image for `project` from `project_dir`.
/// Returns `Ok(None)` when the project uses a flat colour.
pub fn load_background_source(
    project: &Project,
    project_dir: &std::path::Path,
) -> Result<Option<RgbaImage>, crate::error::BackgroundError> {
    let Some(rel) = &project.background.image else {
        return Ok(None);
    };
    let path = project_dir.join(rel);
    let bytes = std::fs::read(&path)
        .map_err(|e| crate::error::BackgroundError::Decode(format!("{}: {e}", path.display())))?;
    crate::background::decode_source(&bytes).map(Some)
}

/// Convert the project's background settings into pipeline parameters.
pub fn background_params(project: &Project) -> BackgroundParams {
    let bg = &project.background;
    BackgroundParams {
        fit: bg.fit,
        focal: [
            bg.focal.x.clamp(0.0, 1.0) as f32,
            bg.focal.y.clamp(0.0, 1.0) as f32,
        ],
        blur_sigma: bg.blur_sigma.clamp(0.0, 32.0) as f32,
        darken: bg.darken.clamp(0.0, 0.9) as f32,
        colours: bg.colours.clamp(2, 64),
        dither: bg.dither,
        fallback: canonical_hex(&bg.fallback_colour)
            .and_then(|h| Rgb565::from_hex(&h))
            .map(|v| v.to_rgb8())
            .unwrap_or([0, 0, 0]),
    }
}

fn tiny_table() -> Result<GlyphSet, PackError> {
    let glyphs: Vec<Bitmap> = tiny_digit_set()
        .into_iter()
        .map(|px| Bitmap {
            w: TINY_W,
            h: TINY_H,
            pixels: px,
        })
        .collect();
    GlyphSet::new(glyphs)
}

fn opaque_bitmap(w: u32, h: u32, pixels: Vec<Pixel>) -> Bitmap {
    Bitmap {
        w: w as u16,
        h: h as u16,
        pixels,
    }
}

fn pack_error_to_issue(e: PackError) -> Issue {
    match e {
        PackError::Image(ImageError::RowTooLong { row, len }) => Issue::new(
            IssueCode::RowTooLong,
            format!("An encoded image row needs {len} bytes of RLE (row {row}); the limit is 2047 bytes."),
        )
        .with_hint("Reduce the font size or use Auto-fit background."),
        PackError::Image(ImageError::BlobTooLarge(n)) => Issue::new(
            IssueCode::GlyphBad,
            format!("An encoded image blob is {n} bytes; the limit is 65,535 bytes."),
        )
        .with_hint("Reduce the font size or simplify the background."),
        PackError::Image(other) => Issue::new(
            IssueCode::GlyphBad,
            format!("An image could not be encoded: {other}."),
        ),
        PackError::TooManyStyles(n) => Issue::new(
            IssueCode::TooManyDigitStyles,
            format!(
                "The face needs {n} digit styles, but the watch format supports at most {NUM_TABLES} (font + size + colour combinations)."
            ),
        )
        .with_hint("Use the same font, size and colour on some Time elements."),
        PackError::PackTooLarge(size, max) => Issue::new(
            IssueCode::FileTooLarge,
            format!("The face pack would be {size} bytes; the limit is {max} bytes."),
        )
        .with_hint("Use Auto-fit background to shrink the background image."),
        PackError::ElementStream(msg) => Issue::new(
            IssueCode::ElementStreamBad,
            format!("The element stream is invalid: {msg}."),
        ),
        PackError::TableIndex(i) => Issue::new(
            IssueCode::ElementStreamBad,
            format!("Digit table index {i} is out of range."),
        ),
        PackError::Parse { offset, message } => Issue::new(
            IssueCode::ParseError,
            format!("Pack parse error at offset {offset}: {message}."),
        ),
    }
}

fn font_issue(el: &Element, err: &TextError, size: u32) -> Issue {
    match err {
        TextError::CellTooLarge { w, h } => Issue::new(
            IssueCode::FontTooLarge,
            format!(
                "Font size {size} px makes digit cells {w}×{h} px for '{}', which is too large for the {CANVAS_W}×{CANVAS_H} canvas.",
                el.name
            ),
        )
        .with_hint("Reduce the font size or press Fit to canvas."),
        TextError::SizeOutOfRange(v) => Issue::new(
            IssueCode::FontTooLarge,
            format!(
                "Element '{}' has font size {v} px; sizes must be {MIN_FONT_SIZE}–{MAX_FONT_SIZE} px.",
                el.name
            ),
        )
        .with_hint("Use a size between 8 and 240 px."),
        other => Issue::new(
            IssueCode::InvalidFont,
            format!("Element '{}' cannot use its font: {other}.", el.name),
        )
        .with_hint("Choose another font or the face font."),
    }
}

#[derive(Clone, PartialEq, Eq)]
struct StyleKey {
    font_id: String,
    size_px: u32,
    colour: String,
}

struct TableSpec {
    key: StyleKey,
    colour: Rgb565,
    masks: Arc<DigitMasks>,
}

struct WorkElement {
    positions: [(i32, i32); 4],
    masks: Arc<DigitMasks>,
    colour: Rgb565,
    table_index: u8,
}

fn cached_masks(
    cache: &mut HashMap<(String, u32), Result<Arc<DigitMasks>, TextError>>,
    font: &FontInfo,
    size_px: u32,
) -> Result<Arc<DigitMasks>, TextError> {
    let key = (font.id.clone(), size_px);
    if let Some(r) = cache.get(&key) {
        return r.clone();
    }
    let r = rasterise_digits(&font.bytes, size_px).map(Arc::new);
    cache.insert(key, r.clone());
    r
}

/// Run the full face pipeline. Never panics on bad project data; problems are
/// returned as `issues` with `pack == None`.
pub fn compute_face(inputs: &FaceInputs) -> FaceComputation {
    let project = inputs.project;
    let fonts = inputs.fonts;
    let (hh, mm) = inputs.preview_time;
    let (hh, mm) = (hh.min(23), mm.min(59));
    let digits = [hh / 10, hh % 10, mm / 10, mm % 10];

    let mut issues: Vec<Issue> = Vec::new();

    // --- project-level compatibility -------------------------------------
    if let crate::project::Compatibility::ReadOnly(msg) = project.compatibility() {
        issues.push(Issue::new(IssueCode::InvalidElement, msg));
    }

    // --- background --------------------------------------------------------
    let params = background_params(project);
    if project.background.image.is_some() && inputs.background_source.is_none() {
        issues.push(
            Issue::new(
                IssueCode::MissingBackground,
                format!(
                    "Background image '{}' is missing or could not be loaded; the fallback colour is used instead.",
                    project.background.image.as_deref().unwrap_or("")
                ),
            )
            .with_hint("Pick the background image again, or use a flat colour."),
        );
    }
    let processed = process_background(inputs.background_source, &params);
    if !processed.fits() {
        match &processed.encode_error {
            Some(crate::error::BackgroundError::RowTooLong { row, len }) => {
                issues.push(
                    Issue::new(
                        IssueCode::RowTooLong,
                        format!(
                            "Background row {row} needs {len} bytes of RLE; the limit is 2047 bytes per row."
                        ),
                    )
                    .with_hint("Use Auto-fit background or increase the blur."),
                );
            }
            Some(crate::error::BackgroundError::TooLargeForWatch { size }) => {
                issues.push(
                    Issue::new(
                        IssueCode::BackgroundTooLarge,
                        format!(
                            "Background image is {:.1} KB; the limit is 64 KB.",
                            *size as f64 / 1024.0
                        ),
                    )
                    .with_hint("Use Auto-fit background or increase the blur."),
                );
            }
            Some(other) => {
                issues.push(
                    Issue::new(
                        IssueCode::BackgroundBad,
                        format!("Background image could not be encoded: {other}."),
                    )
                    .with_hint("Try another image or use Auto-fit background."),
                );
            }
            None => {}
        }
    }

    // --- elements: fonts, colours, tables and geometry ---------------------
    let mut table_specs: Vec<TableSpec> = Vec::new();
    let mut works: Vec<WorkElement> = Vec::new();
    let mut glyph_cells: Vec<ElementCells> = Vec::new();
    let mut mask_cache: HashMap<(String, u32), Result<Arc<DigitMasks>, TextError>> = HashMap::new();
    let mut digital_time_count = 0usize;

    for el in &project.elements {
        if el.kind != KIND_DIGITAL_TIME {
            continue;
        }
        digital_time_count += 1;

        // Effective font with availability check.
        let font_ref = el.style.font.as_deref().unwrap_or(&project.fonts.face_font);
        let font = match fonts.get(font_ref) {
            Some(f) => f,
            None => {
                let owner = if el.style.font.is_some() {
                    format!("Element '{}'", el.name)
                } else {
                    "Face font".to_string()
                };
                issues.push(
                    Issue::new(
                        IssueCode::InvalidFont,
                        format!("{owner} references font '{font_ref}', which is not available; Google Sans Bold is used instead."),
                    )
                    .with_hint("Pick an available font in the Elements or Fonts section."),
                );
                fonts.default_face_font()
            }
        };

        // Colour.
        let colour_hex = match canonical_hex(&el.style.colour) {
            Some(c) => c,
            None => {
                issues.push(
                    Issue::new(
                        IssueCode::InvalidElement,
                        format!(
                            "Element '{}' has an invalid colour '{}'; white is used instead.",
                            el.name, el.style.colour
                        ),
                    )
                    .with_hint("Pick a colour with the swatch or enter #RRGGBB."),
                );
                "#FFFFFF".to_string()
            }
        };
        let colour = Rgb565::from_hex(&colour_hex).unwrap_or(Rgb565::WHITE);

        // Size + masks.
        let size = el.style.size_px;
        if !(MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&size) {
            let err = TextError::SizeOutOfRange(size);
            issues.push(font_issue(el, &err, size));
            continue;
        }
        let masks = match cached_masks(&mut mask_cache, font, size) {
            Ok(m) => m,
            Err(e) => {
                issues.push(font_issue(el, &e, size));
                continue;
            }
        };

        // Style → digit table.
        let key = StyleKey {
            font_id: font.id.clone(),
            size_px: size,
            colour: colour_hex.clone(),
        };
        let table_index = match table_specs.iter().position(|t| t.key == key) {
            Some(i) => Some(i as u8),
            None => {
                if table_specs.len() < NUM_TABLES {
                    table_specs.push(TableSpec {
                        key,
                        colour,
                        masks: masks.clone(),
                    });
                    Some((table_specs.len() - 1) as u8)
                } else {
                    issues.push(
                        Issue::new(
                            IssueCode::TooManyDigitStyles,
                            format!(
                                "Element '{}' needs a {}th font/size/colour style, but the watch format supports at most {NUM_TABLES} digit tables.",
                                el.name,
                                table_specs.len() + 1
                            ),
                        )
                        .with_hint("Reuse the same font, size and colour on some Time elements."),
                    );
                    None
                }
            }
        };

        // Geometry.
        let geom = layout_geometry(el.x, el.y, masks.w, masks.h, &el.time_spec());
        let fits = geom.fits;
        if !fits {
            issues.push(
                Issue::new(
                    IssueCode::TimeDoesNotFit,
                    format!(
                        "Time element '{}' does not fit on the canvas: its box is {}×{} px and leaves the {CANVAS_W}×{CANVAS_H} canvas.",
                        el.name, geom.bounds.2, geom.bounds.3
                    ),
                )
                .with_hint("Move it, reduce the font size, or press Fit to canvas."),
            );
        }
        glyph_cells.push(ElementCells {
            element_id: el.id.clone(),
            cells: geom.positions,
            cell_w: masks.w,
            cell_h: masks.h,
            bounds: geom.bounds,
            table_index,
            fits,
        });
        if let Some(ti) = table_index {
            works.push(WorkElement {
                positions: geom.positions,
                masks,
                colour,
                table_index: ti,
            });
        }
    }

    if digital_time_count == 0 {
        issues.push(
            Issue::new(
                IssueCode::ElementStreamBad,
                "The face has no elements; add a Time element.",
            )
            .with_hint("Use Elements → Time to add a digital clock."),
        );
    }

    // --- direct composition (also the fallback preview) --------------------
    let mut face_rgb = processed.rgb.clone();
    {
        let w = CANVAS_W as i32;
        let h = CANVAS_H as i32;
        for work in &works {
            for i in 0..4 {
                let digit = digits[i] as usize;
                let mask = &work.masks.masks[digit];
                let (ox, oy) = work.positions[i];
                let cw = work.masks.w as i32;
                let ch = work.masks.h as i32;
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
                        blend_over(&mut face_rgb[at..at + 3], work.colour, a);
                    }
                }
            }
        }
    }

    let thumb_src = downscale_thumb(&face_rgb);
    let thumb_pixels = thumb_rgb_to_pixels(&thumb_src);
    let thumb_rgb = pixels_to_rgb(&thumb_pixels);

    // --- build + validate the pack (only when no issue is known already) ---
    let mut pack: Option<Vec<u8>> = None;
    let mut layout: Option<PackLayout> = None;
    let mut computed_total = 0usize;

    if issues.is_empty() && works.len() == digital_time_count {
        match build_pack(&processed.pixels, &table_specs, &works, &thumb_pixels) {
            Ok(build) => {
                computed_total = build.layout.total;
                let val_issues = validate_old_v3(&build.bytes);
                if val_issues.is_empty() {
                    pack = Some(build.bytes);
                    layout = Some(build.layout);
                } else {
                    issues.extend(val_issues);
                }
            }
            Err(e) => issues.push(pack_error_to_issue(e)),
        }
    }

    // When a pack exists, the face image is derived from it (and must match
    // the direct composition).
    if let Some(bytes) = &pack {
        match compose_pack(bytes, hh, mm) {
            Ok(composed) => {
                debug_assert_eq!(
                    composed.rgb, face_rgb,
                    "pack-derived face differs from direct composition"
                );
                face_rgb = composed.rgb;
            }
            Err(e) => {
                issues.push(pack_error_to_issue(e));
                pack = None;
                layout = None;
            }
        }
    }
    if pack.is_some() && !issues.is_empty() {
        pack = None;
        layout = None;
    }

    let (background_bytes, preview_bytes, glyph_bytes) = match &layout {
        Some(l) => {
            let glyphs: usize = l.glyph_lens.iter().flat_map(|row| row.iter()).sum();
            (l.bg_len, l.preview_len, glyphs)
        }
        None => (0, 0, 0),
    };

    let stats = PackStats {
        total_bytes: if pack.is_some() { computed_total } else { 0 },
        background_bytes,
        preview_bytes,
        glyph_bytes,
        style_tables: table_specs.len(),
        spare_tables: NUM_TABLES.saturating_sub(table_specs.len()),
        element_count: digital_time_count,
        bg_fits: processed.fits(),
        bg_blob_len: processed.blob.as_ref().map(|b| b.len()),
    };

    let pack_sha256 = pack.as_ref().map(|b| sha256_hex(b));

    FaceComputation {
        pack,
        layout,
        issues,
        face_rgb,
        thumb_rgb,
        bg_preview_rgb: processed.rgb,
        glyph_cells,
        stats,
        pack_sha256,
    }
}

fn build_pack(
    bg_pixels: &[Pixel],
    table_specs: &[TableSpec],
    works: &[WorkElement],
    thumb_pixels: &[Pixel],
) -> Result<crate::layout::PackBuild, PackError> {
    let background = opaque_bitmap(CANVAS_W, CANVAS_H, bg_pixels.to_vec());
    let mut tables: Vec<GlyphSet> = Vec::with_capacity(NUM_TABLES);
    for idx in 0..NUM_TABLES {
        if let Some(spec) = table_specs.get(idx) {
            tables.push(spec.masks.glyph_set(spec.colour)?);
        } else {
            tables.push(tiny_table()?);
        }
    }
    let elements: Vec<TimeElementDef> = works
        .iter()
        .map(|w| TimeElementDef {
            tables: [w.table_index; 4],
            positions: w.positions.map(|(x, y)| (x.max(0) as u16, y.max(0) as u16)),
        })
        .collect();
    let preview = opaque_bitmap(THUMB_W, THUMB_H, thumb_pixels.to_vec());
    let input = FaceInput {
        background,
        tables,
        elements,
        preview,
    };
    input.build()
}

/// Build a new default Time element for `project`: row layout, white, digit
/// gap 6, colon gap 22, face font; the largest size in 48–92 px (step 4)
/// whose box fits within 224 × 200 px, centred on the canvas. Falls back to
/// the stacked layout at 92 px if no row fits.
pub fn new_time_element(project: &Project, fonts: &FontStore) -> Element {
    let mut el = Element::new_digital_time(default_time_name(project));
    let font = fonts
        .get(&project.fonts.face_font)
        .unwrap_or_else(|| fonts.default_face_font());
    for step in (0..=11u32).rev() {
        let size = 48 + 4 * step;
        let Ok(masks) = rasterise_digits(&font.bytes, size) else {
            continue;
        };
        let w = 4 * masks.w as u32 + 2 * DEFAULT_DIGIT_GAP + DEFAULT_COLON_GAP;
        let h = masks.h as u32;
        if w <= 224 && h <= 200 {
            el.style.size_px = size;
            el.x = ((CANVAS_W - w) / 2) as i32;
            el.y = ((CANVAS_H - h) / 2) as i32;
            return el;
        }
    }
    // Fallback: stacked at 92 px with the stacked default colon gap.
    el.style.size_px = 92;
    if let Some(t) = el.time.as_mut() {
        t.layout = TimeLayout::Stacked;
        t.colon_gap = DEFAULT_STACKED_COLON_GAP;
    }
    if let Ok(geom) = measure_element_geometry(project, fonts, &el) {
        el.x = ((CANVAS_W as i32 - geom.bounds.2 as i32) / 2).max(0);
        el.y = ((CANVAS_H as i32 - geom.bounds.3 as i32) / 2).max(0);
    }
    el
}

/// **Fit to canvas**: pick the largest integer font size ≤ the current size
/// for which the whole element fits inside 240 × 296 with the current layout
/// and gaps, then clamp the position so the box lies inside the canvas.
/// Returns the chosen size, or [`TextError::NoFit`] when no size fits.
pub fn fit_to_canvas(
    project: &Project,
    fonts: &FontStore,
    el: &mut Element,
) -> Result<u32, TextError> {
    let font = effective_font(project, el, fonts);
    let spec = el.time_spec();
    let current = el.style.size_px.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
    for size in (MIN_FONT_SIZE..=current).rev() {
        let masks = match rasterise_digits(&font.bytes, size) {
            Ok(m) => m,
            Err(TextError::CellTooLarge { .. }) | Err(TextError::SizeOutOfRange(_)) => continue,
            Err(e) => return Err(e),
        };
        let geom = layout_geometry(0, 0, masks.w, masks.h, &spec);
        if geom.bounds.2 <= CANVAS_W && geom.bounds.3 <= CANVAS_H {
            el.style.size_px = size;
            let max_x = (CANVAS_W - geom.bounds.2) as i32;
            let max_y = (CANVAS_H - geom.bounds.3) as i32;
            el.x = el.x.clamp(0, max_x.max(0));
            el.y = el.y.clamp(0, max_y.max(0));
            return Ok(size);
        }
    }
    Err(TextError::NoFit)
}

/// Called after switching arrangement or changing gaps: reduce the font size
/// (stepping down from the current size) only while the element would
/// otherwise overflow the canvas; then clamp the position to the canvas.
/// Returns `Some(new_size)` when the size was reduced.
pub fn reclamp_element(
    project: &Project,
    fonts: &FontStore,
    el: &mut Element,
) -> Result<Option<u32>, TextError> {
    let geom = measure_element_geometry(project, fonts, el)?;
    if geom.bounds.2 <= CANVAS_W && geom.bounds.3 <= CANVAS_H {
        let max_x = CANVAS_W as i32 - geom.bounds.2 as i32;
        let max_y = CANVAS_H as i32 - geom.bounds.3 as i32;
        el.x = el.x.clamp(0, max_x.max(0));
        el.y = el.y.clamp(0, max_y.max(0));
        return Ok(None);
    }
    let font = effective_font(project, el, fonts);
    let spec = el.time_spec();
    let current = el.style.size_px;
    for size in (MIN_FONT_SIZE..current).rev() {
        let Ok(masks) = rasterise_digits(&font.bytes, size) else {
            continue;
        };
        let g = layout_geometry(0, 0, masks.w, masks.h, &spec);
        if g.bounds.2 <= CANVAS_W && g.bounds.3 <= CANVAS_H {
            el.style.size_px = size;
            let max_x = (CANVAS_W - g.bounds.2) as i32;
            let max_y = (CANVAS_H - g.bounds.3) as i32;
            el.x = el.x.clamp(0, max_x.max(0));
            el.y = el.y.clamp(0, max_y.max(0));
            return Ok(Some(size));
        }
    }
    Ok(None)
}

/// Run background Auto-fit on the project, adopting the first fitting blur /
/// colour-count setting. Returns true when a fitting setting was found.
pub fn auto_fit_background(project: &mut Project, source: Option<&RgbaImage>) -> bool {
    let params = background_params(project);
    match auto_fit(source, &params) {
        Some(found) => {
            project.background.blur_sigma = found.blur_sigma as f64;
            project.background.colours = found.colours;
            project.background.dither = found.dither;
            true
        }
        None => false,
    }
}
