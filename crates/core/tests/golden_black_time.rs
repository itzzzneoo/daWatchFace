//! Golden test: the reference on-device black clock pack must be reproduced
//! byte-for-byte. The fixture-backed checks are ignored by default because the
//! reference packs are not part of the published source tree; they expect a
//! `test-faces/` folder next to the workspace root and run with
//! `cargo test --workspace -- --include-ignored`.

use dawatchface_core::layout::{Bitmap, FaceInput, GlyphSet, TimeElementDef};
use dawatchface_core::pack::{parse_pack, validate_old_v3};
use dawatchface_core::pixel::{Pixel, Rgb565};
use dawatchface_core::render::compose_pack;
use dawatchface_core::tinyfont::tiny_digit_set;
use dawatchface_core::{CANVAS_H, CANVAS_W, NUM_TABLES, THUMB_H, THUMB_W};

const ON: Pixel = Pixel::OPAQUE_WHITE;
const OFF: Pixel = Pixel {
    a: 0,
    v: Rgb565::BLACK,
};

fn seg_rects(w: i32, h: i32, t: i32, gap: i32) -> [(char, i32, i32, i32, i32); 7] {
    let mid = h / 2;
    [
        ('a', t, w - t - 1, 0, t - 1),
        ('f', 0, t - 1, t + gap, mid - 1),
        ('b', w - t, w - 1, t + gap, mid - 1),
        ('g', t, w - t - 1, mid - t / 2, mid + t / 2 - 1),
        ('e', 0, t - 1, mid, h - t - gap - 1),
        ('c', w - t, w - 1, mid, h - t - gap - 1),
        ('d', t, w - t - 1, h - t, h - 1),
    ]
}

fn segs_for(n: u8) -> &'static str {
    match n {
        0 => "abcdef",
        1 => "bc",
        2 => "abged",
        3 => "abgcd",
        4 => "fgbc",
        5 => "afgcd",
        6 => "afgecd",
        7 => "abc",
        8 => "abcdefg",
        9 => "abcdfg",
        _ => unreachable!(),
    }
}

/// Segment digit bitmap matching the reference black-clock encoder.
fn digit_bitmap(n: u8, w: u16, h: u16, t: i32) -> Bitmap {
    let (wi, hi) = (w as i32, h as i32);
    let mut on = std::collections::HashSet::new();
    if n == 1 {
        let x0 = wi / 2 - t / 2;
        for x in x0..x0 + t {
            for y in 0..hi {
                on.insert((x, y));
            }
        }
    } else {
        let rects = seg_rects(wi, hi, t, 2);
        for s in segs_for(n).chars() {
            let (_, x0, x1, y0, y1) = rects.iter().find(|r| r.0 == s).unwrap();
            for y in *y0..=*y1 {
                for x in *x0..=*x1 {
                    on.insert((x, y));
                }
            }
        }
    }
    let mut pixels = Vec::with_capacity((w as usize) * (h as usize));
    for y in 0..hi {
        for x in 0..wi {
            pixels.push(if on.contains(&(x, y)) { ON } else { OFF });
        }
    }
    Bitmap::new(w, h, pixels).unwrap()
}

fn solid(w: u16, h: u16, px: Pixel) -> Bitmap {
    Bitmap::new(w, h, vec![px; w as usize * h as usize]).unwrap()
}

const DW: u16 = 48;
const DH: u16 = 76;
const DT: i32 = 7;
const G_SMALL: i32 = 6;
const G_COLON: i32 = 20;

/// Build the reference black-clock input and its expected glyph positions.
fn black_time_input() -> FaceInput {
    let total_w = 4 * DW as i32 + 2 * G_SMALL + G_COLON;
    let x0 = (CANVAS_W as i32 - total_w) / 2;
    let y0 = (CANVAS_H as i32 - DH as i32) / 2;
    let xs = [
        x0,
        x0 + DW as i32 + G_SMALL,
        x0 + DW as i32 + G_SMALL + DW as i32 + G_COLON,
        x0 + DW as i32 + G_SMALL + DW as i32 + G_COLON + DW as i32 + G_SMALL,
    ];
    let ys = [y0; 4];

    let background = solid(CANVAS_W as u16, CANVAS_H as u16, Pixel::OPAQUE_BLACK);
    let big: Vec<Bitmap> = (0..10u8).map(|d| digit_bitmap(d, DW, DH, DT)).collect();
    let tiny: Vec<Bitmap> = tiny_digit_set()
        .into_iter()
        .map(|px| Bitmap::new(8, 12, px).unwrap())
        .collect();
    let mut tables = vec![GlyphSet::new(big).unwrap()];
    for _ in 1..NUM_TABLES {
        tables.push(GlyphSet::new(tiny.clone()).unwrap());
    }

    // Preview 140 x 163: black + scaled white time "1009".
    let sc = 0.52f64;
    let p_dw = (DW as f64 * sc) as i32;
    let p_dh = (DH as f64 * sc) as i32;
    let ptotal = (4.0 * p_dw as f64 + 2.0 * G_SMALL as f64 * sc + G_COLON as f64 * sc) as i32;
    let px0 = (THUMB_W as i32 - ptotal) / 2;
    let py0 = (THUMB_H as i32 - p_dh) / 2;
    let pxs = [
        px0,
        px0 + p_dw + (G_SMALL as f64 * sc) as i32,
        px0 + 2 * p_dw + (G_SMALL as f64 * sc) as i32 + (G_COLON as f64 * sc) as i32,
        px0 + 3 * p_dw
            + (G_SMALL as f64 * sc) as i32
            + (G_COLON as f64 * sc) as i32
            + (G_SMALL as f64 * sc) as i32,
    ];
    let stroke = std::cmp::max(2, (DT as f64 * sc) as i32);
    let mut prev = vec![Pixel::OPAQUE_BLACK; THUMB_W as usize * THUMB_H as usize];
    for (i, ch) in "1009".chars().enumerate() {
        let d = ch.to_digit(10).unwrap() as u8;
        let cell = digit_bitmap(d, p_dw as u16, p_dh as u16, stroke);
        for yy in 0..p_dh {
            for xx in 0..p_dw {
                if cell.pixels[(yy * p_dw + xx) as usize] == ON {
                    let gx = pxs[i] + xx;
                    let gy = py0 + yy;
                    if gx >= 0 && gx < THUMB_W as i32 && gy >= 0 && gy < THUMB_H as i32 {
                        prev[(gy * THUMB_W as i32 + gx) as usize] = ON;
                    }
                }
            }
        }
    }
    let preview = Bitmap::new(THUMB_W as u16, THUMB_H as u16, prev).unwrap();

    FaceInput {
        background,
        tables,
        elements: vec![TimeElementDef {
            tables: [0; 4],
            positions: std::array::from_fn(|k| (xs[k] as u16, ys[k] as u16)),
        }],
        preview,
    }
}

fn test_faces_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("test-faces")
}

#[test]
#[ignore = "requires optional external fixtures in test-faces/"]
fn reproduces_black_time_bin_byte_for_byte() {
    let input = black_time_input();
    let build = input.build().expect("black_time builds");
    let expected = std::fs::read(test_faces_dir().join("black_time.bin")).expect("fixture present");

    assert_eq!(build.bytes.len(), 22_228);
    assert_eq!(build.bytes.len(), expected.len());
    if build.bytes != expected {
        let first = build
            .bytes
            .iter()
            .zip(expected.iter())
            .position(|(a, b)| a != b)
            .unwrap();
        panic!(
            "first differing byte at offset {first}: built {:#04x}, expected {:#04x}",
            build.bytes[first], expected[first]
        );
    }
    assert_eq!(
        dawatchface_core::fsutil::sha256_hex(&build.bytes),
        "d8b73798d5d3d02be39a0c17f9a6409aea71b6187b8543995da003a1596f144d"
    );
}

#[test]
fn black_time_layout_matches_documented_offsets() {
    let build = black_time_input().build().unwrap();
    let l = &build.layout;
    assert_eq!(l.preview_off, 18_708);
    assert_eq!(l.section_off, 412);
    assert_eq!(l.bg_off, 420);
    assert_eq!(l.preview_len, 3_520); // raw 140x163 preview image blob
    assert_eq!(l.total, 22_228);
    for row in &l.glyph_offsets {
        for off in row {
            assert_eq!(off % 4, 0);
            assert_ne!(*off, 18_708);
        }
    }
    let parsed = parse_pack(&build.bytes).unwrap();
    assert_eq!(parsed.section_off, 412);
    assert_eq!(parsed.bg_off, 420);
    assert_eq!(parsed.preview_off, 18_708);
    assert_eq!(parsed.tables.len(), 4);
    match &parsed.elements[0] {
        dawatchface_core::pack::ParsedElement::DigitalTime(t) => {
            assert_eq!(t.tables, [0, 0, 0, 0]);
            assert_eq!(t.positions, [(8, 110), (62, 110), (130, 110), (184, 110)]);
        }
        other => panic!("unexpected element {other:?}"),
    }
}

#[test]
#[ignore = "requires optional external fixtures in test-faces/"]
fn black_time_fixture_validates_clean_and_builder_agrees() {
    let bytes = std::fs::read(test_faces_dir().join("black_time.bin")).unwrap();
    let issues = validate_old_v3(&bytes);
    assert!(issues.is_empty(), "fixture issues: {issues:?}");
    let built = black_time_input().build().unwrap();
    assert!(validate_old_v3(&built.bytes).is_empty());
    // Compose 10:09 from the pack: white digits on black at the expected
    // positions; the digit '1' bar starts at x = 8 + 24 - 3 = 29..36.
    let face = compose_pack(&bytes, 10, 9).unwrap();
    let at = |x: usize, y: usize| {
        let i = (y * 240 + x) * 3;
        [face.rgb[i], face.rgb[i + 1], face.rgb[i + 2]]
    };
    assert_eq!(at(0, 0), [0, 0, 0]);
    assert_eq!(at(30, 115), [255, 255, 255]);
    assert_eq!(at(8, 110), [0, 0, 0]);
    // Hours '0' at x=62: top bar rows 110..116 spans x 69..102.
    assert_eq!(at(85, 113), [255, 255, 255]);
    // And the fixture renders identically at the preview time.
    let built_face = compose_pack(&built.bytes, 10, 9).unwrap();
    assert_eq!(face.rgb, built_face.rgb);
}
