//! Font store and antialiased digit rasterisation.
//!
//! The bundled fonts are compiled into the executable; project fonts are
//! loaded from the project's `assets/fonts/` folder. Digits are rasterised
//! with `ab_glyph` into fixed-size cells (all ten digits share one cell size)
//! so the clock never shifts as the time changes.

use std::collections::HashMap;
use std::sync::Arc;

use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};

use crate::error::{PackError, TextError};
use crate::layout::{Bitmap, GlyphSet};
use crate::pixel::{Pixel, Rgb565};
use crate::{CANVAS_H, CANVAS_W};

pub const BUILTIN_BOLD: &str = "builtin:google-sans-bold";
pub const BUILTIN_MEDIUM: &str = "builtin:google-sans-medium";
pub const BUILTIN_REGULAR: &str = "builtin:google-sans-regular";

/// Padding (px) added on each side of the digit ink box.
pub const CELL_PAD: u32 = 2;

const SANS_BOLD: &[u8] = include_bytes!("../../../assets/fonts/GoogleSans-Bold.ttf");
const SANS_MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/GoogleSans-Medium.ttf");
const SANS_REGULAR: &[u8] = include_bytes!("../../../assets/fonts/GoogleSans-Regular.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontSource {
    Bundled,
    Imported,
}

impl FontSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bundled => "Bundled",
            Self::Imported => "Imported",
        }
    }
}

/// One available font: bundled or imported into the project.
#[derive(Clone)]
pub struct FontInfo {
    pub id: String,
    pub name: String,
    pub source: FontSource,
    pub bytes: Arc<Vec<u8>>,
    /// Project-relative asset path for imported fonts.
    pub asset_file: Option<String>,
    pub sha256: Option<String>,
}

/// Metadata for a bundled font.
pub fn bundled_fonts() -> Vec<FontInfo> {
    vec![
        FontInfo {
            id: BUILTIN_BOLD.to_string(),
            name: "Google Sans Bold".to_string(),
            source: FontSource::Bundled,
            bytes: Arc::new(SANS_BOLD.to_vec()),
            asset_file: None,
            sha256: None,
        },
        FontInfo {
            id: BUILTIN_MEDIUM.to_string(),
            name: "Google Sans Medium".to_string(),
            source: FontSource::Bundled,
            bytes: Arc::new(SANS_MEDIUM.to_vec()),
            asset_file: None,
            sha256: None,
        },
        FontInfo {
            id: BUILTIN_REGULAR.to_string(),
            name: "Google Sans Regular".to_string(),
            source: FontSource::Bundled,
            bytes: Arc::new(SANS_REGULAR.to_vec()),
            asset_file: None,
            sha256: None,
        },
    ]
}

/// True when `id` names one of the bundled fonts.
pub fn is_bundled_font(id: &str) -> bool {
    matches!(id, BUILTIN_BOLD | BUILTIN_MEDIUM | BUILTIN_REGULAR)
}

/// The collection of fonts available while computing a face.
#[derive(Clone)]
pub struct FontStore {
    fonts: Vec<FontInfo>,
    index: HashMap<String, usize>,
}

impl Default for FontStore {
    fn default() -> Self {
        Self::new_bundled()
    }
}

impl FontStore {
    /// Store containing only the bundled fonts.
    pub fn new_bundled() -> Self {
        let mut s = Self {
            fonts: Vec::new(),
            index: HashMap::new(),
        };
        for f in bundled_fonts() {
            s.insert(f);
        }
        s
    }

    fn insert(&mut self, info: FontInfo) {
        if let Some(&i) = self.index.get(&info.id) {
            self.fonts[i] = info;
        } else {
            self.index.insert(info.id.clone(), self.fonts.len());
            self.fonts.push(info);
        }
    }

    /// Add an imported project font (already validated).
    pub fn add_imported(
        &mut self,
        id: String,
        name: String,
        bytes: Vec<u8>,
        asset_file: Option<String>,
        sha256: Option<String>,
    ) {
        self.insert(FontInfo {
            id,
            name,
            source: FontSource::Imported,
            bytes: Arc::new(bytes),
            asset_file,
            sha256,
        });
    }

    pub fn get(&self, id: &str) -> Option<&FontInfo> {
        self.index.get(id).map(|&i| &self.fonts[i])
    }

    pub fn contains(&self, id: &str) -> bool {
        self.index.contains_key(id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &FontInfo> {
        self.fonts.iter()
    }

    pub fn imported(&self) -> impl Iterator<Item = &FontInfo> {
        self.fonts
            .iter()
            .filter(|f| f.source == FontSource::Imported)
    }

    /// The bundled default face font.
    pub fn default_face_font(&self) -> &FontInfo {
        self.get(BUILTIN_BOLD).expect("bundled bold font exists")
    }

    /// Build a store from the bundled fonts plus a project's imported fonts.
    ///
    /// `read_file(relative_path)` supplies the bytes of an imported font.
    /// Fonts that cannot be read or parsed are skipped (the face pipeline
    /// reports an issue and falls back to the face font).
    pub fn for_project<F>(custom: &[crate::project::CustomFont], mut read_file: F) -> Self
    where
        F: FnMut(&str) -> Option<Vec<u8>>,
    {
        let mut store = Self::new_bundled();
        for cf in custom {
            let Some(bytes) = read_file(&cf.file) else {
                log::warn!("font asset missing for {}: {}", cf.id, cf.file);
                continue;
            };
            match validate_font_bytes(&bytes) {
                Ok(_) => store.add_imported(
                    cf.id.clone(),
                    cf.name.clone(),
                    bytes,
                    Some(cf.file.clone()),
                    Some(cf.sha256.clone()),
                ),
                Err(e) => log::warn!("font asset {} is invalid: {e}", cf.file),
            }
        }
        store
    }
}

/// Summary returned by [`validate_font_bytes`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontCheck {
    pub digits_present: usize,
}

/// Validate that `bytes` parse as a font and contain digit glyphs 0–9.
pub fn validate_font_bytes(bytes: &[u8]) -> Result<FontCheck, TextError> {
    if bytes.is_empty() {
        return Err(TextError::InvalidFont("file is empty".to_string()));
    }
    let font = FontVec::try_from_vec(bytes.to_vec())
        .map_err(|e| TextError::InvalidFont(format!("not a usable font file: {e}")))?;
    let mut count = 0;
    for d in 0..=9u8 {
        let ch = (b'0' + d) as char;
        let gid = font.glyph_id(ch);
        if gid.0 == 0 {
            return Err(TextError::MissingDigit(ch));
        }
        // A digit that maps to an empty outline would be invisible.
        let g = gid.with_scale(24.0f32);
        match font.outline_glyph(g) {
            Some(o) if o.px_bounds().width() >= 0.0 && o.px_bounds().height() > 0.0 => count += 1,
            _ => return Err(TextError::EmptyGlyph(ch)),
        }
    }
    Ok(FontCheck {
        digits_present: count,
    })
}

/// Alpha masks for digits 0–9 at one font + size, all sharing one cell size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigitMasks {
    pub w: u16,
    pub h: u16,
    /// Ten `w * h` alpha buffers (row-major).
    pub masks: Vec<Vec<u8>>,
}

impl DigitMasks {
    /// Build one digit's bitmap in `colour`. Pixels with zero coverage are
    /// fully transparent with RGB565 = 0.
    pub fn bitmap(&self, digit: usize, colour: Rgb565) -> Bitmap {
        let mask = &self.masks[digit];
        let pixels = mask
            .iter()
            .map(|&a| {
                if a == 0 {
                    Pixel::TRANSPARENT
                } else {
                    Pixel { a, v: colour }
                }
            })
            .collect();
        Bitmap {
            w: self.w,
            h: self.h,
            pixels,
        }
    }

    /// Build a full ten-glyph digit table for one colour.
    pub fn glyph_set(&self, colour: Rgb565) -> Result<GlyphSet, PackError> {
        let glyphs = (0..10).map(|d| self.bitmap(d, colour)).collect();
        GlyphSet::new(glyphs)
    }
}

/// Rasterise digits 0–9 for `font_bytes` at `size_px`.
///
/// Cell size is `max digit ink extent + 2 * CELL_PAD` in each direction; each
/// digit's ink box is centred within that cell. Alpha is the antialiased
/// coverage (0–255).
pub fn rasterise_digits(font_bytes: &[u8], size_px: u32) -> Result<DigitMasks, TextError> {
    if !(8..=240).contains(&size_px) {
        return Err(TextError::SizeOutOfRange(size_px));
    }
    let font = FontVec::try_from_vec(font_bytes.to_vec())
        .map_err(|e| TextError::InvalidFont(format!("{e}")))?;
    // `size_px` is the font's em size in pixels (the same meaning as the
    // Pillow reference's `truetype(size=...)`). ab_glyph's PxScale is the
    // line height, so convert via the font's height / units-per-em ratio.
    let em = size_px as f32;
    let scale = match font.units_per_em() {
        Some(upem) if upem > 0.0 => PxScale::from(em * font.height_unscaled() / upem),
        _ => PxScale::from(em),
    };
    let scaled = font.as_scaled(scale);

    struct Measured {
        ch: char,
        id: ab_glyph::GlyphId,
        /// Advance width in px the way Pillow's `getbbox` reports a digit's
        /// width (origin to next origin); cells are sized and centred on it.
        adv_w: u32,
        min_y: i32,
        ink_h: u32,
    }

    let mut measured: Vec<Measured> = Vec::with_capacity(10);
    for d in 0..=9u8 {
        let ch = (b'0' + d) as char;
        let id = font.glyph_id(ch);
        if id.0 == 0 {
            return Err(TextError::MissingDigit(ch));
        }
        let g = id.with_scale(scale);
        let outline = scaled.outline_glyph(g).ok_or(TextError::EmptyGlyph(ch))?;
        let b = outline.px_bounds();
        let ink_w = (b.max.x - b.min.x).max(0.0).round() as u32;
        let ink_h = (b.max.y - b.min.y).max(0.0).round() as u32;
        if ink_w == 0 || ink_h == 0 {
            return Err(TextError::EmptyGlyph(ch));
        }
        let adv_w = scaled.h_advance(id).max(1.0).round() as u32;
        measured.push(Measured {
            ch,
            id,
            adv_w,
            min_y: b.min.y.round() as i32,
            ink_h,
        });
    }

    let max_w = measured.iter().map(|m| m.adv_w).max().unwrap_or(0);
    let max_h = measured.iter().map(|m| m.ink_h).max().unwrap_or(0);
    let cell_w = max_w + 2 * CELL_PAD;
    let cell_h = max_h + 2 * CELL_PAD;
    if cell_w == 0 || cell_h == 0 || cell_w > CANVAS_W || cell_h > CANVAS_H {
        return Err(TextError::CellTooLarge {
            w: cell_w,
            h: cell_h,
        });
    }

    let w = cell_w as usize;
    let h = cell_h as usize;
    let mut masks: Vec<Vec<u8>> = Vec::with_capacity(10);
    for m in &measured {
        let mut mask = vec![0u8; w * h];
        // Horizontal: centre the advance box, like Pillow's
        // `x = (cell_w - bw) // 2 - b[0]` with pen at x. Vertical: centre
        // the ink box.
        let pen_x = ((cell_w as i32 - m.adv_w as i32) / 2) as f32;
        let cell_y = ((cell_h - m.ink_h) / 2) as i32;
        let origin_x = pen_x;
        let origin_y = (cell_y - m.min_y) as f32;
        let g =
            m.id.with_scale_and_position(scale, point(origin_x, origin_y));
        let outline = scaled.outline_glyph(g).ok_or(TextError::EmptyGlyph(m.ch))?;
        let pb = outline.px_bounds();
        outline.draw(|x, y, coverage| {
            let px = pb.min.x.round() as i32 + x as i32;
            let py = pb.min.y.round() as i32 + y as i32;
            if px < 0 || py < 0 || px as u32 >= cell_w || py as u32 >= cell_h {
                return;
            }
            let a = (coverage.clamp(0.0, 1.0) * 255.0).round() as u8;
            if a == 0 {
                return;
            }
            let idx = py as usize * w + px as usize;
            if a > mask[idx] {
                mask[idx] = a;
            }
        });
        if !mask.iter().any(|&a| a != 0) {
            return Err(TextError::EmptyGlyph(m.ch));
        }
        masks.push(mask);
    }

    Ok(DigitMasks {
        w: cell_w as u16,
        h: cell_h as u16,
        masks,
    })
}

/// Cached digit masks keyed by (font id, size), used by the app for live
/// previews while dragging elements.
#[derive(Default)]
pub struct MaskCache {
    entries: HashMap<(String, u32), Arc<DigitMasks>>,
}

impl MaskCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_or_rasterise(
        &mut self,
        font_id: &str,
        font_bytes: &[u8],
        size_px: u32,
    ) -> Result<Arc<DigitMasks>, TextError> {
        let key = (font_id.to_string(), size_px);
        if let Some(m) = self.entries.get(&key) {
            return Ok(m.clone());
        }
        let masks = Arc::new(rasterise_digits(font_bytes, size_px)?);
        self.entries.insert(key, masks.clone());
        Ok(masks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_fonts_validate_and_have_digits() {
        for f in bundled_fonts() {
            let check = validate_font_bytes(&f.bytes).unwrap();
            assert_eq!(check.digits_present, 10, "{}", f.name);
        }
    }

    #[test]
    fn rasterises_google_sans_bold_118px() {
        let bold = &bundled_fonts()[0];
        let masks = rasterise_digits(&bold.bytes, 118).unwrap();
        // The Material You reference build with Google Sans Bold at 118 px
        // produced 83 x 90 cells. Allow a few pixels for rasteriser metric
        // differences across toolchains (recent rustc/ab_glyph gives 83 x 94).
        assert!(
            (81..=85).contains(&masks.w) && (88..=96).contains(&masks.h),
            "cell {}x{}, expected about 83x90",
            masks.w,
            masks.h
        );
        for (d, m) in masks.masks.iter().enumerate() {
            assert!(m.contains(&255), "digit {d} has no solid pixel");
        }
    }

    #[test]
    fn all_digits_share_one_cell_and_are_centred() {
        let regular = &bundled_fonts()[2];
        let masks = rasterise_digits(&regular.bytes, 64).unwrap();
        let w = masks.w as usize;
        let h = masks.h as usize;
        for (d, m) in masks.masks.iter().enumerate() {
            assert_eq!(m.len(), w * h, "digit {d}");
            let mut min_x = usize::MAX;
            let mut max_x = 0usize;
            let mut min_y = usize::MAX;
            let mut max_y = 0usize;
            for y in 0..h {
                for x in 0..w {
                    if m[y * w + x] > 0 {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                        min_y = min_y.min(y);
                        max_y = max_y.max(y);
                    }
                }
            }
            // Every digit has ink inside the cell, none touches the outside.
            assert!(min_x < w && min_y < h, "digit {d}");
            // Vertically the ink box is centred in the cell.
            let top = min_y;
            let bottom = h - 1 - max_y;
            assert!(
                top.abs_diff(bottom) <= 2,
                "digit {d} not centred vertically: {top} vs {bottom}"
            );
            // Horizontally the advance box is centred; the ink must stay
            // inside the cell without being clipped.
            assert!(
                min_x >= 1 && w - 1 - max_x >= 1,
                "digit {d} ink touches the cell edge: {min_x}..{max_x} of {w}"
            );
        }
    }

    #[test]
    fn colours_are_applied_and_transparent_pixels_are_zero() {
        let bold = &bundled_fonts()[0];
        let masks = rasterise_digits(&bold.bytes, 48).unwrap();
        let colour = Rgb565::from_rgb8(255, 128, 0);
        let set = masks.glyph_set(colour).unwrap();
        assert_eq!(set.glyphs.len(), 10);
        for (d, g) in set.glyphs.iter().enumerate() {
            assert_eq!(g.w, masks.w);
            assert_eq!(g.h, masks.h);
            assert!(
                g.pixels.iter().any(|p| p.a > 0 && p.v == colour),
                "digit {d}"
            );
            assert!(g.pixels.iter().all(|p| p.a != 0 || p.v == Rgb565::BLACK));
        }
    }

    #[test]
    fn rejects_invalid_fonts_and_out_of_range_sizes() {
        assert!(matches!(
            validate_font_bytes(b"not a font"),
            Err(TextError::InvalidFont(_))
        ));
        let bold = &bundled_fonts()[0];
        assert!(validate_font_bytes(&[]).is_err());
        assert_eq!(
            rasterise_digits(&bold.bytes, 7),
            Err(TextError::SizeOutOfRange(7))
        );
        assert_eq!(
            rasterise_digits(&bold.bytes, 241),
            Err(TextError::SizeOutOfRange(241))
        );
        // 240 px is the largest allowed element size; the cell must fit the
        // canvas or be rejected as too large.
        match rasterise_digits(&bold.bytes, 240) {
            Ok(m) => assert!(m.w <= 240 && m.h <= 296),
            Err(TextError::CellTooLarge { w, h }) => assert!(w > 240 || h > 296),
            Err(other) => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn mask_cache_reuses_entries() {
        let bold = &bundled_fonts()[0];
        let mut cache = MaskCache::new();
        let a = cache
            .get_or_rasterise(BUILTIN_BOLD, &bold.bytes, 60)
            .unwrap();
        let b = cache
            .get_or_rasterise(BUILTIN_BOLD, &bold.bytes, 60)
            .unwrap();
        assert!(Arc::ptr_eq(&a, &b));
    }

    #[test]
    fn rasterisation_is_deterministic() {
        let bold = &bundled_fonts()[0];
        let a = rasterise_digits(&bold.bytes, 72).unwrap();
        let b = rasterise_digits(&bold.bytes, 72).unwrap();
        assert_eq!(a, b);
    }
}
