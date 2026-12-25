//! Shared helpers for the integration tests: a small valid pack built from
//! the tiny spare font, plus byte-poking utilities for validator mutation
//! tests.
#![allow(dead_code)]

use dawatchface_core::layout::{Bitmap, FaceInput, GlyphSet, PackLayout, TimeElementDef};
use dawatchface_core::pixel::{Pixel, Rgb565};
use dawatchface_core::text::{bundled_fonts, rasterise_digits};
use dawatchface_core::tinyfont::tiny_digit_set;
use dawatchface_core::{CANVAS_H, CANVAS_W, NUM_TABLES, THUMB_H, THUMB_W};

pub fn tiny_glyphs() -> Vec<Bitmap> {
    tiny_digit_set()
        .into_iter()
        .map(|px| Bitmap::new(8, 12, px).unwrap())
        .collect()
}

pub fn tiny_set() -> GlyphSet {
    GlyphSet::new(tiny_glyphs()).unwrap()
}

/// A Google Sans Bold digit table at `size_px` (white).
pub fn bold_set(size_px: u32) -> GlyphSet {
    let bold = &bundled_fonts()[0];
    let masks = rasterise_digits(&bold.bytes, size_px).unwrap();
    masks.glyph_set(Rgb565::WHITE).unwrap()
}

pub fn solid_bitmap(w: u16, h: u16, px: Pixel) -> Bitmap {
    Bitmap::new(w, h, vec![px; w as usize * h as usize]).unwrap()
}

/// A minimal valid pack: black background, four tiny tables, one time element
/// at (10,20) (20,20) (40,20) (50,20) using table 0.
pub fn simple_input() -> FaceInput {
    FaceInput {
        background: solid_bitmap(CANVAS_W as u16, CANVAS_H as u16, Pixel::OPAQUE_BLACK),
        tables: (0..NUM_TABLES).map(|_| tiny_set()).collect(),
        elements: vec![TimeElementDef {
            tables: [0, 0, 0, 0],
            positions: [(10, 20), (20, 20), (40, 20), (50, 20)],
        }],
        preview: solid_bitmap(THUMB_W as u16, THUMB_H as u16, Pixel::OPAQUE_BLACK),
    }
}

pub fn simple_pack() -> (Vec<u8>, PackLayout) {
    let build = simple_input().build().unwrap();
    (build.bytes, build.layout)
}

pub fn rd_u16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

pub fn wr_u16(b: &mut [u8], at: usize, v: u16) {
    b[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

pub fn rd_u32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

pub fn wr_u32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// Insert `n` zero bytes just before the container (offset 350) and fix every
/// absolute offset so the pack still parses: header `container_off` is NOT
/// shifted back (that is the point of the TableTerminator mutation). All
/// stored offsets after the insertion point are increased by `n`.
pub fn insert_before_container(mut b: Vec<u8>, n: usize) -> Vec<u8> {
    assert_eq!(b.len() % 4, 0);
    let old_cont = rd_u16(&b, 14) as usize;
    assert_eq!(old_cont, 350);
    let old_preview = rd_u32(&b, 4) as usize;
    let old_section = rd_u32(&b, old_cont + 2) as usize;
    let old_bg = rd_u32(&b, old_cont + 16) as usize;
    let mut glyphs: Vec<u32> = Vec::with_capacity(NUM_TABLES * 10);
    for t in 0..NUM_TABLES {
        let base = 16 + t * 83;
        for d in 0..10 {
            glyphs.push(rd_u32(&b, base + 3 + d * 8));
        }
    }

    let mut out = Vec::with_capacity(b.len() + n);
    out.extend_from_slice(&b[..old_cont]);
    out.extend(std::iter::repeat_n(0u8, n));
    out.extend_from_slice(&b[old_cont..]);
    b = out;

    wr_u32(&mut b, 4, (old_preview + n) as u32);
    wr_u16(&mut b, 14, (old_cont + n) as u16);
    let cont = old_cont + n;
    wr_u32(&mut b, cont + 2, (old_section + n) as u32);
    wr_u32(&mut b, cont + 16, (old_bg + n) as u32);
    let mut k = 0;
    for t in 0..NUM_TABLES {
        let base = 16 + t * 83;
        for d in 0..10 {
            wr_u32(&mut b, base + 3 + d * 8, glyphs[k] + n as u32);
            k += 1;
        }
    }
    b
}

/// Delete `n` zero padding bytes from the element-stream terminator (the 4
/// bytes at `section - 4 .. section`), starting after `skip` kept zero bytes,
/// and shift every later absolute offset back by `n` so the file still
/// parses. With `skip = 0, n = 4` the section header directly follows the
/// element (gap 0); with `skip = 3, n = 1` one zero byte remains (gap 1).
pub fn remove_element_pad(b: Vec<u8>, skip: usize, n: usize) -> Vec<u8> {
    let mut b = b;
    let cont = rd_u16(&b, 14) as usize;
    let preview = rd_u32(&b, 4) as usize;
    let section = rd_u32(&b, cont + 2) as usize;
    let bg = rd_u32(&b, cont + 16) as usize;
    let mut glyphs: Vec<u32> = Vec::with_capacity(NUM_TABLES * 10);
    for t in 0..NUM_TABLES {
        let base = 16 + t * 83;
        for d in 0..10 {
            glyphs.push(rd_u32(&b, base + 3 + d * 8));
        }
    }
    let start = section - 4 + skip;
    assert!(b[start..start + n].iter().all(|&x| x == 0));
    let mut out = Vec::with_capacity(b.len() - n);
    out.extend_from_slice(&b[..start]);
    out.extend_from_slice(&b[start + n..]);
    b = out;
    wr_u32(&mut b, 4, (preview - n) as u32);
    wr_u32(&mut b, cont + 2, (section - n) as u32);
    wr_u32(&mut b, cont + 16, (bg - n) as u32);
    let mut k = 0;
    for t in 0..NUM_TABLES {
        let base = 16 + t * 83;
        for d in 0..10 {
            wr_u32(&mut b, base + 3 + d * 8, glyphs[k] - n as u32);
            k += 1;
        }
    }
    b
}

/// Remove the 4 zero terminator bytes after the element stream (offset
/// 408..412 for a one-element pack) and shift every later absolute offset
/// back by 4, so the section header directly follows the element.
pub fn remove_element_terminator(b: Vec<u8>) -> Vec<u8> {
    remove_element_pad(b, 0, 4)
}

/// Write an all-transparent `w`x`h` glyph image at `off` (the 0x23 blob).
pub fn write_transparent_glyph(b: &mut [u8], off: usize, w: u16, h: u16) {
    let plen = 4 + 4 * (h as usize - 1);
    let row_len = 4usize; // repeat opcode + alpha + rgb565
    wr_u16(b, off, plen as u16);
    let mut o = off + 2;
    wr_u16(b, o, (row_len << 5) as u16);
    o += 2;
    for i in 1..h as usize {
        wr_u16(b, o, (plen + i * row_len) as u16);
        wr_u16(b, o + 2, (row_len << 5) as u16);
        o += 4;
    }
    let mut o = off + plen;
    for _ in 0..h as usize {
        b[o] = 0x80 | (w as u8);
        b[o + 1] = 0; // alpha
        b[o + 2] = 0;
        b[o + 3] = 0;
        o += 4;
    }
}
