//! Compose the displayable face from a finished pack, and build thumbnails.
//!
//! Render is *pack-derived*: the pack bytes are parsed, each glyph blob is
//! decoded, and everything is composited at 240 × 296 using the actual RGB565
//! colours and glyph alpha. The PNG therefore shows exactly
//! what the watch will display at the chosen preview time.

use image::{RgbImage, imageops::FilterType};

use crate::CANVAS_H;
use crate::CANVAS_W;
use crate::THUMB_H;
use crate::THUMB_W;
use crate::error::PackError;
use crate::image_blob::decode_image;
use crate::layout::Bitmap;
use crate::pack::{ParsedElement, parse_pack};
use crate::pixel::{Pixel, Rgb565};

/// A composited face at canvas resolution, row-major RGB8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposedFace {
    pub w: u32,
    pub h: u32,
    pub rgb: Vec<u8>,
}

impl ComposedFace {
    pub fn to_rgb_image(&self) -> RgbImage {
        RgbImage::from_raw(self.w, self.h, self.rgb.clone()).expect("face buffer size matches")
    }
}

/// Alpha-blend one RGB565 source pixel with alpha `a` over an RGB8
/// destination. Matches `out = src * a + dst * (1 - a)` (rounded).
#[inline]
pub fn blend_over(dst: &mut [u8], colour: Rgb565, a: u8) {
    if a == 0 {
        return;
    }
    let src = colour.to_rgb8();
    if a == 255 {
        dst[0] = src[0];
        dst[1] = src[1];
        dst[2] = src[2];
        return;
    }
    let ai = a as u32;
    let inv = 255 - ai;
    for c in 0..3 {
        dst[c] = ((src[c] as u32 * ai + dst[c] as u32 * inv + 127) / 255) as u8;
    }
}

/// Convert opaque RGB8 pixels into RGB565 [`Pixel`]s.
pub fn rgb_to_rgb565_pixels(rgb: &[u8]) -> Vec<Pixel> {
    let mut out = Vec::with_capacity(rgb.len() / 3);
    for chunk in rgb.as_chunks::<3>().0 {
        out.push(Pixel {
            a: 0xFF,
            v: Rgb565::from_rgb8(chunk[0], chunk[1], chunk[2]),
        });
    }
    out
}

/// Composite a pack for preview time `hh:mm` (24-hour, already validated).
///
/// Only digital-time elements (`0x02`) can be rendered; a pack containing
/// other element kinds is rejected.
pub fn compose_pack(pack: &[u8], hh: u8, mm: u8) -> Result<ComposedFace, PackError> {
    let parsed = parse_pack(pack)?;
    if parsed.canvas_w as u32 != CANVAS_W || parsed.canvas_h as u32 != CANVAS_H {
        return Err(PackError::ElementStream(format!(
            "pack canvas is {}x{}, expected {CANVAS_W}x{CANVAS_H}",
            parsed.canvas_w, parsed.canvas_h
        )));
    }
    let w = CANVAS_W as usize;
    let h = CANVAS_H as usize;
    if parsed.background.width != w || parsed.background.height != h {
        return Err(PackError::ElementStream(format!(
            "background is {}x{}, expected {w}x{h}",
            parsed.background.width, parsed.background.height
        )));
    }
    let mut rgb: Vec<u8> = Vec::with_capacity(w * h * 3);
    for p in &parsed.background.pixels {
        rgb.extend_from_slice(&p.v.to_rgb8());
    }

    let digits: [u8; 4] = [hh / 10 % 10, hh % 10, mm / 10 % 10, mm % 10];
    for el in &parsed.elements {
        match el {
            ParsedElement::DigitalTime(t) => {
                for i in 0..4 {
                    let ti = t.tables[i] as usize;
                    let table = parsed.tables.get(ti).ok_or_else(|| {
                        PackError::ElementStream(format!(
                            "time element references missing digit table {ti}"
                        ))
                    })?;
                    let rec = table.glyphs[digits[i] as usize];
                    let off = rec.offset as usize;
                    let end = parsed.preview_off;
                    if off >= end || end > pack.len() {
                        return Err(PackError::ElementStream(format!(
                            "glyph table {ti} digit {} offset {off} is outside the glyph area",
                            digits[i]
                        )));
                    }
                    let dec = decode_image(&pack[off..end], rec.w as usize).map_err(|e| {
                        PackError::ElementStream(format!(
                            "glyph table {ti} digit {} failed to decode: {e}",
                            digits[i]
                        ))
                    })?;
                    if dec.height != rec.h as usize {
                        return Err(PackError::ElementStream(format!(
                            "glyph table {ti} digit {} has height {}, record says {}",
                            digits[i], dec.height, rec.h
                        )));
                    }
                    let (x0, y0) = t.positions[i];
                    for gy in 0..dec.height {
                        let cy = y0 as usize + gy;
                        if cy >= h {
                            continue;
                        }
                        for gx in 0..dec.width {
                            let cx = x0 as usize + gx;
                            if cx >= w {
                                continue;
                            }
                            let px = dec.pixels[gy * dec.width + gx];
                            if px.a == 0 {
                                continue;
                            }
                            let at = (cy * w + cx) * 3;
                            blend_over(&mut rgb[at..at + 3], px.v, px.a);
                        }
                    }
                }
            }
            ParsedElement::Other { tag, .. } => {
                return Err(PackError::ElementStream(format!(
                    "cannot render unsupported element type {tag:#04x}"
                )));
            }
        }
    }

    Ok(ComposedFace {
        w: CANVAS_W,
        h: CANVAS_H,
        rgb,
    })
}

/// Extract one glyph bitmap (strict) from `pack` using the parsed record.
pub fn decode_glyph_from_pack(
    pack: &[u8],
    offset: u32,
    w: u16,
    h: u16,
    preview_off: usize,
) -> Result<Bitmap, PackError> {
    let off = offset as usize;
    if off >= preview_off || preview_off > pack.len() {
        return Err(PackError::ElementStream(format!(
            "glyph offset {off} is outside the glyph area (preview at {preview_off})"
        )));
    }
    let dec = decode_image(&pack[off..preview_off], w as usize)
        .map_err(|e| PackError::ElementStream(format!("glyph at {off} failed to decode: {e}")))?;
    if dec.height != h as usize {
        return Err(PackError::ElementStream(format!(
            "glyph at {off} decodes to height {} but record says {h}",
            dec.height
        )));
    }
    Bitmap::new(w, h, dec.pixels).map_err(PackError::from)
}

/// Encode an 8-bit RGB buffer (`w * h * 3` bytes) as a PNG.
pub fn encode_png_rgb(rgb: &[u8], w: u32, h: u32) -> Result<Vec<u8>, String> {
    let want = (w as usize)
        .checked_mul(h as usize)
        .and_then(|n| n.checked_mul(3))
        .ok_or_else(|| "image dimensions overflow".to_string())?;
    if rgb.len() != want {
        return Err(format!(
            "RGB buffer is {} bytes, expected {w}x{h}x3 = {want}",
            rgb.len()
        ));
    }
    let img = RgbImage::from_raw(w, h, rgb.to_vec())
        .ok_or_else(|| "RGB buffer size mismatch".to_string())?;
    let mut out = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .map_err(|e| format!("PNG encode failed: {e}"))?;
    Ok(out)
}

/// Resample a 240 × 296 RGB8 face to the 140 × 163 preview with Lanczos3.
pub fn downscale_thumb(face_rgb: &[u8]) -> Vec<u8> {
    let img = RgbImage::from_raw(CANVAS_W, CANVAS_H, face_rgb.to_vec())
        .expect("face buffer size matches 240x296");
    let thumb = image::imageops::resize(&img, THUMB_W, THUMB_H, FilterType::Lanczos3);
    thumb.into_raw()
}

/// Convert a 140 × 163 RGB8 thumbnail to opaque RGB565 pixels for embedding.
pub fn thumb_rgb_to_pixels(thumb_rgb: &[u8]) -> Vec<Pixel> {
    rgb_to_rgb565_pixels(thumb_rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn black_pack() -> Vec<u8> {
        // Build a tiny functionally valid pack via FaceInput with the tiny
        // font everywhere, a black bg, and one element displaying 10:09.
        use crate::layout::{FaceInput, GlyphSet, TimeElementDef};
        use crate::tinyfont::tiny_digit_set;
        let bg = Bitmap::new(
            CANVAS_W as u16,
            CANVAS_H as u16,
            vec![Pixel::OPAQUE_BLACK; (CANVAS_W * CANVAS_H) as usize],
        )
        .unwrap();
        let tiny: Vec<Bitmap> = tiny_digit_set()
            .into_iter()
            .map(|px| Bitmap::new(8, 12, px).unwrap())
            .collect();
        let tables: Vec<GlyphSet> = (0..4)
            .map(|_| GlyphSet::new(tiny.clone()).unwrap())
            .collect();
        let preview = Bitmap::new(
            THUMB_W as u16,
            THUMB_H as u16,
            vec![Pixel::OPAQUE_BLACK; (THUMB_W * THUMB_H) as usize],
        )
        .unwrap();
        let el = TimeElementDef {
            tables: [0, 0, 0, 0],
            positions: [(10, 20), (20, 20), (40, 20), (50, 20)],
        };
        let input = FaceInput {
            background: bg,
            tables,
            elements: vec![el],
            preview,
        };
        input.build().unwrap().bytes
    }

    #[test]
    fn composes_digits_over_background() {
        let pack = black_pack();
        let face = compose_pack(&pack, 10, 9).unwrap();
        assert_eq!(face.rgb.len(), 240 * 296 * 3);
        // Pixel at (10,20) is top-left of digit '1' in the tiny font: tiny '1'
        // has its vertical bar at x = W/2 = 4, so the first opaque pixel is at
        // (14, 20).
        let at = |x: usize, y: usize| {
            let i = (y * 240 + x) * 3;
            [face.rgb[i], face.rgb[i + 1], face.rgb[i + 2]]
        };
        assert_eq!(at(13, 20), [0, 0, 0]);
        assert_eq!(at(14, 20), [255, 255, 255]);
        assert_eq!(at(10, 20), [0, 0, 0]);
        // The last digit '9' is at x=50..58, y=20..32; its top bar is opaque.
        assert_eq!(at(51, 20), [255, 255, 255]);
        // Outside the digit cells all is black.
        assert_eq!(at(200, 200), [0, 0, 0]);
    }

    #[test]
    fn thumb_downscale_has_expected_size() {
        let face = vec![128u8; 240 * 296 * 3];
        let thumb = downscale_thumb(&face);
        assert_eq!(thumb.len(), 140 * 163 * 3);
        assert!(thumb.iter().all(|&v| (127..=129).contains(&v)));
    }

    #[test]
    fn downscale_matches_lanczos3() {
        let mut face = vec![0u8; 240 * 296 * 3];
        for y in 0..296 {
            for x in 0..240 {
                let i = (y * 240 + x) * 3;
                face[i] = (x * 255 / 239) as u8;
                face[i + 1] = (y * 255 / 295) as u8;
                face[i + 2] = ((x + y) % 256) as u8;
            }
        }
        let expected = image::imageops::resize(
            &RgbImage::from_raw(240, 296, face.clone()).unwrap(),
            140,
            163,
            FilterType::Lanczos3,
        )
        .into_raw();
        assert_eq!(downscale_thumb(&face), expected);
    }
}
