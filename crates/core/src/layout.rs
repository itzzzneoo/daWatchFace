//! Old-v3 `0x23` pack assembly and layout planning.
//!
//! This mirrors the layout proven on-device by the reference black clock pack:
//!
//! ```text
//! 0..16      header (16 B)
//! 16..348    4 digit tables x 83 B (tables 0..3)
//! 348..350   table terminator 00 00
//! 350..374   container (24 B)
//! 374..      element stream: 0x02 time elements (34 B each)
//! ...        >= 4 zero bytes, padded so section_off % 4 == 0
//! section    section header 04 00 80 00 01 00 00 00
//! section+8  background image (240 x 296, opaque)
//! ...        40 glyph blobs (4 tables x 10 digits), each 4-aligned
//! preview    140 x 163 preview image, 4-aligned
//! EOF        padded to a multiple of 4
//! ```

use crate::error::{ImageError, PackError};
use crate::image_blob::{DecodedImage, encode_image};
use crate::pixel::Pixel;
use crate::{CANVAS_H, CANVAS_W, MAX_PACK_SIZE, NUM_TABLES, SEC_HDR, THUMB_H, THUMB_W};

pub const HEADER_LEN: usize = 16;
pub const TABLE_REC_LEN: usize = 83;
pub const TABLE_TERM_LEN: usize = 2;
pub const CONTAINER_LEN: usize = 24;
pub const TIME_ELEMENT_LEN: usize = 34;
pub const TABLES_END: usize = HEADER_LEN + NUM_TABLES * TABLE_REC_LEN; // 348
pub const CONTAINER_OFF: usize = TABLES_END + TABLE_TERM_LEN; // 350
pub const WIDGET_OFF: usize = CONTAINER_OFF + CONTAINER_LEN; // 374

/// A raster glyph or image: `w * h` pixels in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitmap {
    pub w: u16,
    pub h: u16,
    pub pixels: Vec<Pixel>,
}

impl Bitmap {
    pub fn new(w: u16, h: u16, pixels: Vec<Pixel>) -> Result<Self, ImageError> {
        let expected = w as usize * h as usize;
        if w == 0 || h == 0 {
            return Err(ImageError::ZeroSize);
        }
        if pixels.len() != expected {
            return Err(ImageError::PixelCount {
                got: pixels.len(),
                expected,
            });
        }
        Ok(Self { w, h, pixels })
    }
}

/// One digit table: exactly ten glyph bitmaps for digits 0..=9.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlyphSet {
    pub glyphs: Vec<Bitmap>,
}

impl GlyphSet {
    pub fn new(glyphs: Vec<Bitmap>) -> Result<Self, PackError> {
        if glyphs.len() != 10 {
            return Err(PackError::ElementStream(format!(
                "digit table needs 10 glyphs, got {}",
                glyphs.len()
            )));
        }
        Ok(Self { glyphs })
    }
}

/// A time element: which digit table each of HHMM uses, and the top-left
/// canvas position of each of the four digit cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeElementDef {
    pub tables: [u8; 4],
    pub positions: [(u16, u16); 4],
}

/// Everything needed to assemble a face pack.
#[derive(Debug, Clone)]
pub struct FaceInput {
    pub background: Bitmap,
    pub tables: Vec<GlyphSet>,
    pub elements: Vec<TimeElementDef>,
    pub preview: Bitmap,
}

impl FaceInput {
    pub fn validate_shape(&self) -> Result<(), PackError> {
        if self.tables.len() != NUM_TABLES {
            return Err(PackError::ElementStream(format!(
                "expected exactly {NUM_TABLES} digit tables, got {}",
                self.tables.len()
            )));
        }
        if self.background.w as u32 != CANVAS_W || self.background.h as u32 != CANVAS_H {
            return Err(PackError::ElementStream(format!(
                "background is {}x{}, expected {CANVAS_W}x{CANVAS_H}",
                self.background.w, self.background.h
            )));
        }
        if self.preview.w as u32 != THUMB_W || self.preview.h as u32 != THUMB_H {
            return Err(PackError::ElementStream(format!(
                "preview is {}x{}, expected {THUMB_W}x{THUMB_H}",
                self.preview.w, self.preview.h
            )));
        }
        for (ti, set) in self.tables.iter().enumerate() {
            if set.glyphs.len() != 10 {
                return Err(PackError::ElementStream(format!(
                    "table {ti} has {} glyphs, expected 10",
                    set.glyphs.len()
                )));
            }
            for (d, g) in set.glyphs.iter().enumerate() {
                if g.w == 0 || g.h == 0 || g.pixels.len() != g.w as usize * g.h as usize {
                    return Err(PackError::ElementStream(format!(
                        "table {ti} digit {d} bitmap is malformed"
                    )));
                }
            }
        }
        for e in &self.elements {
            for t in e.tables {
                if t as usize >= NUM_TABLES {
                    return Err(PackError::TableIndex(t));
                }
            }
        }
        Ok(())
    }
}

/// Offsets of the assembled pack, for stats and tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackLayout {
    pub preview_off: usize,
    pub preview_len: usize,
    pub section_off: usize,
    pub bg_off: usize,
    pub bg_len: usize,
    pub widget_off: usize,
    pub widget_len: usize,
    pub element_count: usize,
    pub glyph_offsets: [[usize; 10]; NUM_TABLES],
    pub glyph_lens: [[usize; 10]; NUM_TABLES],
    pub total: usize,
}

#[derive(Debug, Clone)]
pub struct PackBuild {
    pub bytes: Vec<u8>,
    pub layout: PackLayout,
}

pub fn align4(x: usize) -> usize {
    (x + 3) & !3
}

fn put_u16(buf: &mut [u8], at: usize, v: u16) {
    buf[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn put_u32(buf: &mut [u8], at: usize, v: u32) {
    buf[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// Encode a bitmap as a `0x23` image blob.
pub fn encode_bitmap(b: &Bitmap) -> Result<Vec<u8>, ImageError> {
    encode_image(b.w as usize, b.h as usize, &b.pixels)
}

fn decoded_bitmap(dec: DecodedImage) -> Bitmap {
    Bitmap {
        w: dec.width as u16,
        h: dec.height as u16,
        pixels: dec.pixels,
    }
}

impl FaceInput {
    /// Assemble and encode the face into complete pack bytes.
    pub fn build(&self) -> Result<PackBuild, PackError> {
        self.validate_shape()?;

        // 1. Encode every image first so all offsets and sizes are known.
        let bg_blob = encode_bitmap(&self.background)?;
        let mut table_blobs: Vec<Vec<Vec<u8>>> = Vec::with_capacity(NUM_TABLES);
        for set in &self.tables {
            let mut row = Vec::with_capacity(10);
            for g in &set.glyphs {
                row.push(encode_bitmap(g)?);
            }
            table_blobs.push(row);
        }
        let preview_blob = encode_bitmap(&self.preview)?;

        // 2. Fixed front matter.
        let elements_len = self.elements.len() * TIME_ELEMENT_LEN;
        let raw_sec = WIDGET_OFF + elements_len;
        // At least 4 zero bytes after the last element, then pad to 4-align.
        let mut section_off = raw_sec + 4;
        while section_off % 4 != 0 {
            section_off += 1;
        }
        let widget_len = section_off - WIDGET_OFF;
        let bg_off = section_off + SEC_HDR.len();

        // 3. Blob offsets: background, then table 0..3 (10 each), then preview.
        let mut cursor = bg_off + bg_blob.len();
        let mut glyph_offsets = [[0usize; 10]; NUM_TABLES];
        let mut glyph_lens = [[0usize; 10]; NUM_TABLES];
        for t in 0..NUM_TABLES {
            for d in 0..10 {
                cursor = align4(cursor);
                glyph_offsets[t][d] = cursor;
                glyph_lens[t][d] = table_blobs[t][d].len();
                cursor += glyph_lens[t][d];
            }
        }
        let preview_off = align4(cursor);
        let preview_len = preview_blob.len();
        let total = align4(preview_off + preview_len);
        if total > MAX_PACK_SIZE {
            return Err(PackError::PackTooLarge(total, MAX_PACK_SIZE));
        }

        // 4. Allocate and write.
        let mut out = vec![0u8; total];

        // Header.
        out[0] = 0x23;
        out[1] = 0x00;
        out[2] = 0xFF;
        out[3] = 0xFF;
        put_u32(&mut out, 4, preview_off as u32);
        put_u16(&mut out, 8, THUMB_W as u16);
        put_u16(&mut out, 10, THUMB_H as u16);
        put_u16(&mut out, 12, HEADER_LEN as u16);
        put_u16(&mut out, 14, CONTAINER_OFF as u16);

        // Digit tables.
        for t in 0..NUM_TABLES {
            let base = HEADER_LEN + t * TABLE_REC_LEN;
            out[base] = 0x01;
            out[base + 1] = 0x01;
            out[base + 2] = t as u8;
            for d in 0..10 {
                let rec = base + 3 + d * 8;
                put_u32(&mut out, rec, glyph_offsets[t][d] as u32);
                put_u16(&mut out, rec + 4, self.tables[t].glyphs[d].w);
                put_u16(&mut out, rec + 6, self.tables[t].glyphs[d].h);
            }
        }
        // Table terminator is already zero (00 00 at TABLES_END).

        // Container.
        let c = CONTAINER_OFF;
        out[c] = 0x01;
        out[c + 1] = 0x23;
        put_u32(&mut out, c + 2, section_off as u32);
        put_u16(&mut out, c + 6, 0x0001);
        put_u16(&mut out, c + 8, 0x0001);
        put_u16(&mut out, c + 10, 0x0001);
        // c+12..c+16 are zero (00 00 00 00)
        put_u32(&mut out, c + 16, bg_off as u32);
        put_u16(&mut out, c + 20, CANVAS_W as u16);
        put_u16(&mut out, c + 22, CANVAS_H as u16);

        // Element stream.
        let mut w = WIDGET_OFF;
        for e in &self.elements {
            out[w] = 0x01;
            out[w + 1] = 0x02;
            out[w + 2..w + 6].copy_from_slice(&e.tables);
            for (i, pos) in e.positions.iter().enumerate() {
                put_u16(&mut out, w + 6 + i * 4, pos.0);
                put_u16(&mut out, w + 6 + i * 4 + 2, pos.1);
            }
            // 12 reserved zero bytes are already zero.
            w += TIME_ELEMENT_LEN;
        }
        debug_assert_eq!(w + (widget_len - elements_len), section_off);

        // Section header + background + glyphs + preview.
        out[section_off..section_off + SEC_HDR.len()].copy_from_slice(&SEC_HDR);
        out[bg_off..bg_off + bg_blob.len()].copy_from_slice(&bg_blob);
        for t in 0..NUM_TABLES {
            for d in 0..10 {
                let off = glyph_offsets[t][d];
                let blob = &table_blobs[t][d];
                out[off..off + blob.len()].copy_from_slice(blob);
            }
        }
        out[preview_off..preview_off + preview_len].copy_from_slice(&preview_blob);

        let layout = PackLayout {
            preview_off,
            preview_len,
            section_off,
            bg_off,
            bg_len: bg_blob.len(),
            widget_off: WIDGET_OFF,
            widget_len,
            element_count: self.elements.len(),
            glyph_offsets,
            glyph_lens,
            total,
        };
        Ok(PackBuild { bytes: out, layout })
    }
}

/// Decode a [`Bitmap`] from a blob (strict codec).
pub fn decode_bitmap(blob: &[u8], w: u16) -> Result<(Bitmap, usize), ImageError> {
    let dec = crate::image_blob::decode_image(blob, w as usize)?;
    let used = dec.consumed;
    let bmp = decoded_bitmap(dec);
    Ok((bmp, used))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tinyfont::tiny_digit_pixels;

    #[test]
    fn front_matter_offsets_match_format() {
        assert_eq!(TABLES_END, 348);
        assert_eq!(CONTAINER_OFF, 350);
        assert_eq!(WIDGET_OFF, 374);
    }

    #[test]
    fn section_offset_with_one_element_is_412() {
        // 374 + 34 = 408, + 4 pad = 412.
        let raw = WIDGET_OFF + TIME_ELEMENT_LEN;
        let mut sec = raw + 4;
        while sec % 4 != 0 {
            sec += 1;
        }
        assert_eq!(sec, 412);
        assert_eq!(sec + 8, 420);
        let _ = tiny_digit_pixels(0);
    }
}
