//! Validator mutation tests: starting from a valid pack, each mutation must
//! trigger the documented [`IssueCode`].

mod common;

use common::*;
use dawatchface_core::error::IssueCode;
use dawatchface_core::layout::{FaceInput, TimeElementDef};
use dawatchface_core::pack::validate_old_v3;
use dawatchface_core::{MAX_PACK_SIZE, NUM_TABLES};

fn codes(bytes: &[u8]) -> Vec<IssueCode> {
    validate_old_v3(bytes).iter().map(|i| i.code).collect()
}

fn assert_has(bytes: &[u8], code: IssueCode) {
    let all = validate_old_v3(bytes);
    let list: Vec<IssueCode> = all.iter().map(|i| i.code).collect();
    assert!(
        list.contains(&code),
        "expected {code:?}, got {list:?}: {}",
        dawatchface_core::pack::describe_validation(&all)
    );
}

#[test]
fn base_pack_is_valid() {
    let (b, l) = simple_pack();
    assert!(validate_old_v3(&b).is_empty(), "{:?}", validate_old_v3(&b));
    assert_eq!(l.section_off, 412);
    assert_eq!(l.bg_off, 420);
    assert_eq!(l.widget_off, 374);
    assert_eq!(l.bg_off, 420);
    assert_eq!(l.glyph_offsets[0][0], 3972);
    assert_eq!(b.len() % 4, 0);
}

#[test]
fn bad_magic() {
    let (mut b, _) = simple_pack();
    b[0] = 0x22;
    assert_has(&b, IssueCode::BadMagic);

    let (mut b, _) = simple_pack();
    b[2] = 0x00;
    assert_has(&b, IssueCode::BadMagic);
}

#[test]
fn file_too_small_and_parse_error() {
    let (b, _) = simple_pack();
    let small = &b[..100];
    assert_has(small, IssueCode::FileTooSmall);
    assert_has(small, IssueCode::ParseError);
}

#[test]
fn file_too_large() {
    let (mut b, _) = simple_pack();
    b.resize(MAX_PACK_SIZE + 4, 0);
    assert_has(&b, IssueCode::FileTooLarge);
}

#[test]
fn unaligned_file_size() {
    let (mut b, _) = simple_pack();
    b.push(0);
    assert_eq!(codes(&b), vec![IssueCode::UnalignedFileSize]);
}

#[test]
fn preview_not_aligned() {
    let (b, l) = simple_pack();
    let off = l.preview_off;
    let mut out = Vec::with_capacity(b.len() + 1);
    out.extend_from_slice(&b[..off]);
    out.push(0);
    out.extend_from_slice(&b[off..]);
    wr_u32(&mut out, 4, (off + 1) as u32);
    assert_has(&out, IssueCode::PreviewNotAligned);
}

#[test]
fn preview_bad() {
    let (mut b, _) = simple_pack();
    wr_u16(&mut b, 10, 162); // thumb_h != 163
    assert_eq!(codes(&b), vec![IssueCode::PreviewBad]);
}

#[test]
fn table_count_index_and_missing_table() {
    let (mut b, _) = simple_pack();
    b[18] = 1; // table 0 claims index 1
    assert_eq!(codes(&b), vec![IssueCode::TableCount]);

    // Turn table 3's marker into a terminator: only 3 tables remain and the
    // container no longer follows them by 2 bytes.
    let (mut b, _) = simple_pack();
    let t3 = 16 + 3 * 83;
    b[t3] = 0;
    b[t3 + 1] = 0;
    let c = codes(&b);
    assert!(c.contains(&IssueCode::TableCount), "{c:?}");
    assert!(c.contains(&IssueCode::TableTerminator), "{c:?}");
}

#[test]
fn table_terminator() {
    let (b, l) = simple_pack();
    let out = insert_before_container(b, 4);
    let c = codes(&out);
    assert_eq!(c, vec![IssueCode::TableTerminator]);
    assert_eq!(rd_u16(&out, 14), 354);
    assert_eq!(l.section_off + 4, 416);
}

#[test]
fn container_bad() {
    let (mut b, _) = simple_pack();
    b[350] = 0x02; // must be 01 23
    assert_eq!(codes(&b), vec![IssueCode::ContainerBad]);

    let (mut b, _) = simple_pack();
    b[350 + 8] = 0x02; // 01 00 01 00 01 00
    assert_eq!(codes(&b), vec![IssueCode::ContainerBad]);
}

#[test]
fn section_mismatch() {
    let (mut b, l) = simple_pack();
    b[l.section_off] = 0x05;
    assert_eq!(codes(&b), vec![IssueCode::SectionMismatch]);
}

#[test]
fn element_stream_bad() {
    // Non-zero reserved trailing byte.
    let (mut b, _) = simple_pack();
    b[374 + 22] = 1;
    assert_eq!(codes(&b), vec![IssueCode::ElementStreamBad]);

    // Digit table reference out of range.
    let (mut b, _) = simple_pack();
    b[374 + 2] = 7;
    assert_eq!(codes(&b), vec![IssueCode::ElementStreamBad]);

    // Non-zero bytes between the element stream and the section header
    // (the first zero byte ends the stream; anything non-zero after it in
    // the padding is flagged).
    let (mut b, _) = simple_pack();
    b[409] = 1;
    assert_eq!(codes(&b), vec![IssueCode::ElementStreamBad]);
}

#[test]
fn element_stream_empty() {
    let (mut b, _) = simple_pack();
    for x in &mut b[374..412] {
        *x = 0;
    }
    assert_eq!(codes(&b), vec![IssueCode::ElementStreamBad]);
}

#[test]
fn terminator_too_short() {
    // Keep a single zero byte after the element and move the section header
    // right behind it. With 1-byte alignment the offsets also become
    // unaligned (reported as well), but TerminatorTooShort must fire.
    let (b, _) = simple_pack();
    let out = remove_element_pad(b, 3, 1);
    let c = codes(&out);
    assert!(c.contains(&IssueCode::TerminatorTooShort), "{c:?}");

    // Removing all four zero bytes leaves no terminator at all; the parser
    // then cannot find the end of the element stream.
    let (b, _) = simple_pack();
    let out = remove_element_terminator(b);
    assert!(codes(&out).contains(&IssueCode::ParseError));
}

#[test]
fn element_not_supported() {
    // Replace the 0x02 element with a (shorter) 0x15 element, keeping the
    // section offset so the rest of the file stays valid.
    let (mut b, _) = simple_pack();
    for x in &mut b[374..412] {
        *x = 0;
    }
    b[374] = 0x01;
    b[375] = 0x15;
    assert_eq!(codes(&b), vec![IssueCode::ElementNotSupported]);
}

#[test]
fn element_out_of_canvas() {
    let (mut b, _) = simple_pack();
    wr_u16(&mut b, 374 + 6, 235); // x + w = 243 > 240

    assert_eq!(codes(&b), vec![IssueCode::ElementOutOfCanvas]);

    let (mut b, _) = simple_pack();
    wr_u16(&mut b, 374 + 8, 290); // y + h = 302 > 296
    assert_eq!(codes(&b), vec![IssueCode::ElementOutOfCanvas]);
}

#[test]
fn background_transparent_pixel() {
    let (mut b, _) = simple_pack();
    let bg_off = 420usize;
    let plen = 4 + 4 * 295;
    // First row's RLE starts after the header: [0xFF][alpha][0][0]...
    assert_eq!(b[bg_off + plen], 0xFF, "expected a 127-run opcode");
    assert_eq!(b[bg_off + plen + 1], 0xFF, "expected opaque alpha");
    b[bg_off + plen + 1] = 0x00;
    assert_eq!(codes(&b), vec![IssueCode::BackgroundBad]);
}

#[test]
fn glyph_shared_offset() {
    let (mut b, l) = simple_pack();
    let t0d0 = l.glyph_offsets[0][0] as u32;
    wr_u32(&mut b, 16 + 83 + 3, t0d0); // table 1 digit 0 -> table 0 digit 0
    assert_eq!(codes(&b), vec![IssueCode::GlyphShared]);
}

#[test]
fn glyph_transparent() {
    let (b, l) = simple_pack();
    // Pick the spare table glyph with the most room before the next blob.
    let mut best = (0usize, 0usize);
    for d in 0..10 {
        let off = l.glyph_offsets[3][d];
        let next = if d < 9 {
            l.glyph_offsets[3][d + 1]
        } else {
            l.preview_off
        };
        if next - off > best.1 {
            best = (d, next - off);
        }
    }
    assert!(
        best.1 >= 96,
        "no room for a transparent 8x12 glyph: {best:?}"
    );
    let off = l.glyph_offsets[3][best.0];
    let mut out = b;
    write_transparent_glyph(&mut out, off, 8, 12);
    let c = codes(&out);
    assert!(
        c.contains(&IssueCode::GlyphTransparent),
        "expected GlyphTransparent, got {c:?}"
    );
}

#[test]
fn glyph_dims_mismatch() {
    let (mut b, _) = simple_pack();
    wr_u16(&mut b, 16 + 3 + 6, 13); // table 0 digit 0 record says h = 13
    let c = codes(&b);
    assert!(c.contains(&IssueCode::GlyphDimsMismatch), "{c:?}");
    // The table now also has mixed cell sizes.
    assert!(c.contains(&IssueCode::TableDimsMismatch), "{c:?}");
}

#[test]
fn glyph_bad_offset() {
    let (mut b, _l) = simple_pack();
    wr_u32(&mut b, 16 + 3, 421); // unaligned, inside the background blob
    assert_has(&b, IssueCode::GlyphBad);

    let (mut b, l) = simple_pack();
    wr_u32(&mut b, 16 + 3, l.preview_off as u32); // not before preview
    assert_has(&b, IssueCode::GlyphBad);
}

#[test]
fn spare_table_dims() {
    // Table 1 holds big glyphs but no element references it.
    let mut input = simple_input();
    input.tables[1] = bold_set(48);
    let build = input.build().unwrap();
    assert_eq!(codes(&build.bytes), vec![IssueCode::SpareTableDims]);
}

#[test]
fn table_dims_mismatch() {
    // One element mixes tiny (table 0) and big (table 1) cells.
    let mut input = simple_input();
    input.tables[1] = bold_set(48);
    input.elements = vec![TimeElementDef {
        tables: [0, 1, 0, 0],
        positions: [(10, 20), (20, 20), (40, 20), (50, 20)],
    }];
    let build = input.build().unwrap();
    assert_eq!(codes(&build.bytes), vec![IssueCode::TableDimsMismatch]);
}

#[test]
fn trailing_bytes() {
    let (mut b, _) = simple_pack();
    b.extend_from_slice(&[0, 0, 0, 0]);
    assert_eq!(codes(&b), vec![IssueCode::TrailingBytes]);
}

#[test]
fn multi_element_pack_is_valid() {
    let mut input = simple_input();
    input.elements = vec![
        TimeElementDef {
            tables: [0, 0, 0, 0],
            positions: [(10, 20), (20, 20), (40, 20), (50, 20)],
        },
        TimeElementDef {
            tables: [1, 1, 2, 2],
            positions: [(10, 60), (20, 60), (40, 60), (50, 60)],
        },
    ];
    let build = input.build().unwrap();
    assert!(validate_old_v3(&build.bytes).is_empty());
    assert_eq!(build.layout.element_count, 2);
    // Two elements use 4 tables, all 8x12 -> nothing may be flagged.
    let _ = NUM_TABLES;
    let _ = FaceInput::validate_shape;
}
