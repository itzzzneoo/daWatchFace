//! Permissive pack parser and strict old-v3 validator.
//!
//! `parse_pack` walks header → digit tables → container → element stream →
//! background / preview and is used for research (including new-store packs)
//! and as the first stage of validation. `validate_old_v3` re-parses the
//! finished bytes and checks every old-v3 pack rule; it is the only gate used
//! before writing or transferring a pack.

use crate::error::{ImageError, Issue, IssueCode, PackError};
use crate::image_blob::{DecodedImage, decode_image};
use crate::layout::TIME_ELEMENT_LEN;
use crate::{
    CANVAS_H, CANVAS_W, MAX_IMAGE_BLOB, MAX_PACK_SIZE, MIN_PACK_SIZE, NUM_TABLES, SEC_HDR, THUMB_H,
    THUMB_W, TINY_H, TINY_W,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphRecord {
    pub offset: u32,
    pub w: u16,
    pub h: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedTable {
    pub index: u8,
    pub glyphs: Vec<GlyphRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedTimeElement {
    /// Digit-table index per digit: hour tens, hour units, minute tens, minute units.
    pub tables: [u8; 4],
    /// Top-left canvas position of each digit cell.
    pub positions: [(u16, u16); 4],
    /// The 12 reserved trailing bytes (should be zero).
    pub reserved: [u8; 12],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedElement {
    DigitalTime(ParsedTimeElement),
    Other { tag: u8, raw: Vec<u8> },
}

impl ParsedElement {
    pub fn tag(&self) -> u8 {
        match self {
            Self::DigitalTime(_) => 0x02,
            Self::Other { tag, .. } => *tag,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParsedPack {
    pub bytes_len: usize,
    pub preview_off: usize,
    pub thumb_w: u16,
    pub thumb_h: u16,
    pub first_table_off: u16,
    pub container_off: u16,
    pub tables: Vec<ParsedTable>,
    pub tables_end: usize,
    pub container_raw: [u8; 24],
    pub section_off: usize,
    pub bg_off: usize,
    pub canvas_w: u16,
    pub canvas_h: u16,
    pub elements: Vec<ParsedElement>,
    /// Offset of the first zero byte after the last element (end of elements).
    pub elements_end: usize,
    pub background: DecodedImage,
    pub preview: DecodedImage,
}

impl ParsedPack {
    pub fn background_blob_len(&self) -> usize {
        self.background.consumed
    }

    pub fn preview_blob_len(&self) -> usize {
        self.preview.consumed
    }

    /// All 40 glyph records flattened with their table index.
    pub fn glyph_records(&self) -> Vec<(usize, usize, GlyphRecord)> {
        let mut out = Vec::new();
        for (ti, t) in self.tables.iter().enumerate() {
            for (d, g) in t.glyphs.iter().enumerate() {
                out.push((ti, d, *g));
            }
        }
        out
    }
}

fn perr(offset: usize, message: impl Into<String>) -> PackError {
    PackError::Parse {
        offset,
        message: message.into(),
    }
}

fn rd_u16(b: &[u8], at: usize) -> Result<u16, PackError> {
    if at + 2 > b.len() {
        return Err(perr(at, "unexpected end of file reading u16"));
    }
    Ok(u16::from_le_bytes([b[at], b[at + 1]]))
}

fn rd_u32(b: &[u8], at: usize) -> Result<u32, PackError> {
    if at + 4 > b.len() {
        return Err(perr(at, "unexpected end of file reading u32"));
    }
    Ok(u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]))
}

/// Element payload length for the permissive parser, from the packed element
/// framing table. Returns `None` for unknown tags.
fn other_element_len(tag: u8, bytes: &[u8], pos: usize) -> Option<usize> {
    let count_at = |at: usize| -> Option<usize> { bytes.get(pos + at).map(|v| *v as usize) };
    match tag {
        0x04 => Some(63),
        0x06 | 0x07 => Some(26),
        0x0a => Some(19),
        0x0d | 0x0f => Some(12),
        0x12 => count_at(3).map(|c| 7 + c * 8),
        0x15 => Some(8),
        0x1b => count_at(2).map(|c| 7 + c * 8),
        0x23 => Some(10),
        _ => None,
    }
}

/// Parse a pack permissively (used for corpus research and by the validator).
pub fn parse_pack(bytes: &[u8]) -> Result<ParsedPack, PackError> {
    if bytes.len() < 16 {
        return Err(perr(
            0,
            format!("file is only {} bytes; header needs 16", bytes.len()),
        ));
    }
    let preview_off = rd_u32(bytes, 4)? as usize;
    let thumb_w = rd_u16(bytes, 8)?;
    let thumb_h = rd_u16(bytes, 10)?;
    let first_table_off = rd_u16(bytes, 12)?;
    let container_off = rd_u16(bytes, 14)?;
    let cont = container_off as usize;

    // Digit tables.
    let mut tables: Vec<ParsedTable> = Vec::new();
    let mut off = first_table_off as usize;
    let tables_end;
    loop {
        if tables.len() > 16 {
            return Err(perr(off, "too many digit tables"));
        }
        if off + 2 > bytes.len() {
            return Err(perr(off, "digit tables are not terminated"));
        }
        if bytes[off] == 0 && bytes[off + 1] == 0 {
            tables_end = off;
            break;
        }
        if off + 83 > bytes.len() {
            return Err(perr(off, "truncated digit table"));
        }
        if bytes[off] != 0x01 || bytes[off + 1] != 0x01 {
            return Err(perr(
                off,
                format!(
                    "bad digit table marker {:02X} {:02X}",
                    bytes[off],
                    bytes[off + 1]
                ),
            ));
        }
        let index = bytes[off + 2];
        let mut glyphs = Vec::with_capacity(10);
        for d in 0..10 {
            let rec = off + 3 + d * 8;
            let offset = rd_u32(bytes, rec)?;
            let w = rd_u16(bytes, rec + 4)?;
            let h = rd_u16(bytes, rec + 6)?;
            glyphs.push(GlyphRecord { offset, w, h });
        }
        tables.push(ParsedTable { index, glyphs });
        off += 83;
    }

    // Container.
    if cont + 24 > bytes.len() {
        return Err(perr(cont, "container is outside the file"));
    }
    let mut container_raw = [0u8; 24];
    container_raw.copy_from_slice(&bytes[cont..cont + 24]);
    let section_off = rd_u32(bytes, cont + 2)? as usize;
    let bg_off = rd_u32(bytes, cont + 16)? as usize;
    let canvas_w = rd_u16(bytes, cont + 20)?;
    let canvas_h = rd_u16(bytes, cont + 22)?;

    // Element stream starting at container + 24, ending at the first zero byte.
    let mut pos = cont + 24;
    let mut elements: Vec<ParsedElement> = Vec::new();
    loop {
        if pos >= bytes.len() {
            return Err(perr(pos, "element stream is not terminated"));
        }
        if bytes[pos] == 0x00 {
            break;
        }
        if bytes[pos] != 0x01 {
            return Err(perr(pos, format!("bad element prefix {:02X}", bytes[pos])));
        }
        if pos + 2 > bytes.len() {
            return Err(perr(pos, "truncated element header"));
        }
        let tag = bytes[pos + 1];
        let total = if tag == 0x02 {
            TIME_ELEMENT_LEN
        } else {
            match other_element_len(tag, bytes, pos) {
                Some(n) => n,
                None => {
                    return Err(perr(pos, format!("unknown element type {tag:#04x}")));
                }
            }
        };
        if pos + total > bytes.len() {
            return Err(perr(pos, format!("truncated element type {tag:#04x}")));
        }
        if tag == 0x02 {
            let mut tables_idx = [0u8; 4];
            tables_idx.copy_from_slice(&bytes[pos + 2..pos + 6]);
            let mut positions = [(0u16, 0u16); 4];
            for (i, p) in positions.iter_mut().enumerate() {
                let at = pos + 6 + i * 4;
                *p = (rd_u16(bytes, at)?, rd_u16(bytes, at + 2)?);
            }
            let mut reserved = [0u8; 12];
            reserved.copy_from_slice(&bytes[pos + 22..pos + 34]);
            elements.push(ParsedElement::DigitalTime(ParsedTimeElement {
                tables: tables_idx,
                positions,
                reserved,
            }));
        } else {
            elements.push(ParsedElement::Other {
                tag,
                raw: bytes[pos..pos + total].to_vec(),
            });
        }
        pos += total;
    }
    let elements_end = pos;

    // Background and preview images.
    if bg_off >= bytes.len() {
        return Err(perr(bg_off, "background offset is outside the file"));
    }
    if canvas_w == 0 {
        return Err(perr(cont + 20, "canvas width is zero"));
    }
    if preview_off >= bytes.len() {
        return Err(perr(preview_off, "preview offset is outside the file"));
    }
    if thumb_w == 0 {
        return Err(perr(8, "thumbnail width is zero"));
    }
    let background = decode_image(&bytes[bg_off..], canvas_w as usize).map_err(|e| {
        perr(
            bg_off,
            format!("background image at {bg_off} failed to decode: {e}"),
        )
    })?;
    let preview = decode_image(&bytes[preview_off..], thumb_w as usize).map_err(|e| {
        perr(
            preview_off,
            format!("preview image at {preview_off} failed to decode: {e}"),
        )
    })?;

    Ok(ParsedPack {
        bytes_len: bytes.len(),
        preview_off,
        thumb_w,
        thumb_h,
        first_table_off,
        container_off,
        tables,
        tables_end,
        container_raw,
        section_off,
        bg_off,
        canvas_w,
        canvas_h,
        elements,
        elements_end,
        background,
        preview,
    })
}

/// Why a glyph blob referenced by a table record was rejected.
enum GlyphBlobError {
    /// The blob decoded but its height disagrees with the record, or the
    /// record's dimensions are unusable.
    Dims(String),
    /// The blob could not be decoded or lies outside the glyph area.
    Bad(String),
}

/// Decode a glyph blob referenced by a table record, enforcing that the blob
/// fits before `preview_off` and matches the record dimensions.
fn decode_glyph_blob(
    bytes: &[u8],
    rec: GlyphRecord,
    preview_off: usize,
) -> Result<DecodedImage, GlyphBlobError> {
    let off = rec.offset as usize;
    if off >= bytes.len() || off >= preview_off {
        return Err(GlyphBlobError::Bad(format!(
            "offset {off} is outside (background, preview)"
        )));
    }
    if rec.w == 0 || rec.h == 0 {
        return Err(GlyphBlobError::Dims(format!(
            "record dimensions {}x{} are zero",
            rec.w, rec.h
        )));
    }
    let dec = decode_image(&bytes[off..preview_off], rec.w as usize)
        .map_err(|e| GlyphBlobError::Bad(format!("blob at {off} failed to decode: {e}")))?;
    if dec.height != rec.h as usize {
        return Err(GlyphBlobError::Dims(format!(
            "blob at {off} has height {} but record says {}",
            dec.height, rec.h
        )));
    }
    if dec.consumed >= MAX_IMAGE_BLOB {
        return Err(GlyphBlobError::Bad(format!(
            "blob at {off} is {} bytes (limit 65535)",
            dec.consumed
        )));
    }
    Ok(dec)
}

/// Strict validation of a finished pack in the old-v3 layout.
///
/// Returns an empty vector when the pack is valid. Each issue carries a stable
/// [`IssueCode`] and a human-readable message.
pub fn validate_old_v3(bytes: &[u8]) -> Vec<Issue> {
    let mut issues: Vec<Issue> = Vec::new();
    let len = bytes.len();

    // --- raw header checks ---
    if len < 4 || bytes[0] != 0x23 || bytes[1] != 0x00 {
        issues.push(Issue::new(
            IssueCode::BadMagic,
            "The file does not start with the watch-face magic bytes 23 00.",
        ));
    }
    if len >= 4 && (bytes[2] != 0xFF || bytes[3] != 0xFF) {
        issues.push(Issue::new(
            IssueCode::BadMagic,
            format!(
                "Header bytes 2-3 are {:02X} {:02X}; expected FF FF.",
                bytes[2], bytes[3]
            ),
        ));
    }
    if len < MIN_PACK_SIZE {
        issues.push(Issue::new(
            IssueCode::FileTooSmall,
            format!("The pack is {len} bytes; the watch requires at least {MIN_PACK_SIZE}."),
        ));
    }
    if len > MAX_PACK_SIZE {
        issues.push(Issue::new(
            IssueCode::FileTooLarge,
            format!("The pack is {len} bytes; the watch limit is {MAX_PACK_SIZE}."),
        ));
    }
    if len % 4 != 0 {
        issues.push(Issue::new(
            IssueCode::UnalignedFileSize,
            format!("The pack size {len} is not a multiple of 4."),
        ));
    }

    let parsed = match parse_pack(bytes) {
        Ok(p) => p,
        Err(e) => {
            issues.push(Issue::new(
                IssueCode::ParseError,
                format!("The pack could not be parsed: {e}"),
            ));
            return issues;
        }
    };

    // --- header fields ---
    if parsed.first_table_off != 16 {
        issues.push(Issue::new(
            IssueCode::TableCount,
            format!(
                "The first digit table offset is {}; expected 0x0010 (16).",
                parsed.first_table_off
            ),
        ));
    }
    if parsed.preview_off % 4 != 0 {
        issues.push(Issue::new(
            IssueCode::PreviewNotAligned,
            format!(
                "The preview offset {} is not 4-byte aligned.",
                parsed.preview_off
            ),
        ));
    }
    if parsed.container_off as usize != parsed.tables_end + 2 {
        issues.push(Issue::new(
            IssueCode::TableTerminator,
            format!(
                "TABLES: container offset {} does not equal table end + 2 ({}).",
                parsed.container_off,
                parsed.tables_end + 2
            ),
        ));
    }

    // --- tables ---
    if parsed.tables.len() != NUM_TABLES {
        issues.push(Issue::new(
            IssueCode::TableCount,
            format!(
                "The pack has {} digit tables; the old-v3 layout requires {NUM_TABLES}.",
                parsed.tables.len()
            ),
        ));
        // Keep going only if at least one table exists so glyph checks make sense.
    }
    for (i, t) in parsed.tables.iter().enumerate() {
        if t.index != i as u8 {
            issues.push(Issue::new(
                IssueCode::TableCount,
                format!(
                    "Digit table {i} has index {}; tables must be numbered 0..{} sequentially.",
                    t.index,
                    parsed.tables.len().saturating_sub(1)
                ),
            ));
        }
    }

    // --- container ---
    {
        let c = &parsed.container_raw;
        let mut bad: Vec<String> = Vec::new();
        if c[0] != 0x01 || c[1] != 0x23 {
            bad.push(format!(
                "bytes 0-1 are {:02X} {:02X}, expected 01 23",
                c[0], c[1]
            ));
        }
        if c[6..12] != [0x01, 0x00, 0x01, 0x00, 0x01, 0x00] {
            bad.push("bytes 6-11 are not 01 00 01 00 01 00".to_string());
        }
        if c[12..16] != [0, 0, 0, 0] {
            bad.push("bytes 12-15 are not zero".to_string());
        }
        if parsed.canvas_w as u32 != CANVAS_W || parsed.canvas_h as u32 != CANVAS_H {
            bad.push(format!(
                "canvas is {}x{}, expected {CANVAS_W}x{CANVAS_H}",
                parsed.canvas_w, parsed.canvas_h
            ));
        }
        if !bad.is_empty() {
            issues.push(Issue::new(
                IssueCode::ContainerBad,
                format!("Container is invalid: {}.", bad.join("; ")),
            ));
        }
    }

    // --- section + background placement ---
    let sec = parsed.section_off;
    let bg_off = parsed.bg_off;
    if sec % 4 != 0 {
        issues.push(Issue::new(
            IssueCode::SectionMismatch,
            format!("Section offset {sec} is not 4-byte aligned."),
        ));
    }
    if bg_off % 4 != 0 {
        issues.push(Issue::new(
            IssueCode::SectionMismatch,
            format!("Background offset {bg_off} is not 4-byte aligned."),
        ));
    }
    if bg_off != sec + 8 {
        issues.push(Issue::new(
            IssueCode::SectionMismatch,
            format!(
                "Background offset {bg_off} does not equal section offset + 8 ({}).",
                sec + 8
            ),
        ));
    }
    if sec + 8 > len || bytes.get(sec..sec + 8) != Some(&SEC_HDR[..]) {
        issues.push(Issue::new(
            IssueCode::SectionMismatch,
            format!(
                "Section header at {sec} is not 04 00 80 00 01 00 00 00 (or lies outside the file)."
            ),
        ));
    }

    // --- element stream ---
    let elem_end = parsed.elements_end;
    let mut has_time_element = false;
    for (i, el) in parsed.elements.iter().enumerate() {
        match el {
            ParsedElement::DigitalTime(t) => {
                has_time_element = true;
                if t.reserved.iter().any(|b| *b != 0) {
                    issues.push(Issue::new(
                        IssueCode::ElementStreamBad,
                        format!("Time element {i} has non-zero reserved bytes."),
                    ));
                }
                let mut dims: Option<(u16, u16)> = None;
                for (digit, &ti) in t.tables.iter().enumerate() {
                    let ti_usize = ti as usize;
                    match parsed.tables.get(ti_usize) {
                        None => {
                            issues.push(Issue::new(
                                IssueCode::ElementStreamBad,
                                format!(
                                    "Time element {i} digit {digit} references digit table {ti}, which does not exist."
                                ),
                            ));
                        }
                        Some(tab) => {
                            let first = tab.glyphs.first().copied();
                            if let Some(g) = first {
                                // all glyphs in a table must share dimensions
                                if tab.glyphs.iter().any(|r| r.w != g.w || r.h != g.h) {
                                    issues.push(Issue::new(
                                        IssueCode::TableDimsMismatch,
                                        format!(
                                            "Digit table {ti_usize} does not have one cell size for all ten digits."
                                        ),
                                    ));
                                }
                                match dims {
                                    None => dims = Some((g.w, g.h)),
                                    Some(d) if d != (g.w, g.h) => {
                                        issues.push(Issue::new(
                                            IssueCode::TableDimsMismatch,
                                            format!(
                                                "Time element {i} uses digit tables with different cell sizes ({}x{} vs {}x{}).",
                                                d.0, d.1, g.w, g.h
                                            ),
                                        ));
                                    }
                                    _ => {}
                                }
                                let (x, y) = t.positions[digit];
                                if x as u32 + g.w as u32 > CANVAS_W
                                    || y as u32 + g.h as u32 > CANVAS_H
                                {
                                    issues.push(Issue::new(
                                        IssueCode::ElementOutOfCanvas,
                                        format!(
                                            "Time element {i} digit {digit} at ({x},{y}) with cell {}x{} leaves the {CANVAS_W}x{CANVAS_H} canvas.",
                                            g.w, g.h
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            ParsedElement::Other { tag, .. } => {
                issues.push(Issue::new(
                    IssueCode::ElementNotSupported,
                    format!(
                        "Element type {tag:#04x} is not supported by this version; only digital time (0x02) can be exported."
                    ),
                ));
            }
        }
    }
    // Element stream must be followed by at least 4 zero bytes before section,
    // and section must be exactly where the zero padding ends.
    if sec < elem_end {
        issues.push(Issue::new(
            IssueCode::ElementStreamBad,
            format!("Section offset {sec} overlaps the element stream (ends at {elem_end})."),
        ));
    } else if sec > len {
        issues.push(Issue::new(
            IssueCode::ElementStreamBad,
            format!("Section offset {sec} is outside the file ({len} bytes)."),
        ));
    } else {
        let gap = sec - elem_end;
        if gap < 4 {
            issues.push(Issue::new(
                IssueCode::TerminatorTooShort,
                format!(
                    "Only {gap} zero byte(s) follow the last element before the section header; at least 4 are required."
                ),
            ));
        }
        if bytes[elem_end..sec].iter().any(|b| *b != 0) {
            issues.push(Issue::new(
                IssueCode::ElementStreamBad,
                "Non-zero bytes appear between the element stream terminator and the section header.",
            ));
        }
        if parsed.elements.is_empty() {
            issues.push(Issue::new(
                IssueCode::ElementStreamBad,
                "The face has no elements; at least one digital-time element is required.",
            ));
        }
    }
    let _ = has_time_element;

    // --- background ---
    {
        let bg = &parsed.background;
        let limit_start = bg_off;
        let mut bg_bad = false;
        if parsed.canvas_w as u32 != CANVAS_W || parsed.canvas_h as u32 != CANVAS_H {
            bg_bad = true;
        }
        if bg.width as u32 != CANVAS_W || bg.height as u32 != CANVAS_H {
            issues.push(Issue::new(
                IssueCode::BackgroundBad,
                format!(
                    "The background decodes to {}x{}; expected {CANVAS_W}x{CANVAS_H}.",
                    bg.width, bg.height
                ),
            ));
            bg_bad = true;
        }
        if bg.pixels.iter().any(|p| p.a != 0xFF) {
            issues.push(Issue::new(
                IssueCode::BackgroundBad,
                "The background contains transparent pixels; it must be fully opaque.",
            ));
            bg_bad = true;
        }
        if bg.consumed >= MAX_IMAGE_BLOB {
            issues.push(Issue::new(
                IssueCode::BackgroundTooLarge,
                format!(
                    "The background image is {} bytes; the limit is 65,535.",
                    bg.consumed
                ),
            ));
            bg_bad = true;
        }
        if limit_start + bg.consumed > len {
            bg_bad = true;
        }
        let _ = bg_bad;
    }

    // --- glyph tables ---
    let mut seen_offsets: std::collections::HashMap<u32, (usize, usize)> =
        std::collections::HashMap::new();
    for (ti, table) in parsed.tables.iter().enumerate() {
        for (d, rec) in table.glyphs.iter().enumerate() {
            let off = rec.offset as usize;
            if off % 4 != 0 {
                issues.push(Issue::new(
                    IssueCode::GlyphBad,
                    format!("Glyph table {ti} digit {d} offset {off} is not 4-byte aligned."),
                ));
            }
            if let Some((pti, pd)) = seen_offsets.insert(rec.offset, (ti, d)) {
                issues.push(Issue::new(
                    IssueCode::GlyphShared,
                    format!(
                        "Glyph table {ti} digit {d} shares blob offset {off} with table {pti} digit {pd}; every glyph record needs its own blob."
                    ),
                ));
            }
            match decode_glyph_blob(bytes, *rec, parsed.preview_off) {
                Ok(dec) => {
                    if dec.pixels.iter().all(|p| p.a == 0) {
                        issues.push(Issue::new(
                            IssueCode::GlyphTransparent,
                            format!(
                                "Glyph table {ti} digit {d} is fully transparent; spare glyphs must contain opaque pixels."
                            ),
                        ));
                    }
                }
                Err(GlyphBlobError::Dims(msg)) => {
                    issues.push(Issue::new(
                        IssueCode::GlyphDimsMismatch,
                        format!("Glyph table {ti} digit {d}: {msg}."),
                    ));
                }
                Err(GlyphBlobError::Bad(msg)) => {
                    issues.push(Issue::new(
                        IssueCode::GlyphBad,
                        format!("Glyph table {ti} digit {d}: {msg}."),
                    ));
                }
            }
        }
    }

    // --- spare tables: any table not referenced by a time element must be 8x12 ---
    let mut referenced = [false; NUM_TABLES];
    for el in &parsed.elements {
        if let ParsedElement::DigitalTime(t) = el {
            for &ti in &t.tables {
                if (ti as usize) < NUM_TABLES {
                    referenced[ti as usize] = true;
                }
            }
        }
    }
    for (ti, table) in parsed.tables.iter().enumerate() {
        if ti < NUM_TABLES && !referenced[ti] {
            let bad_dim = table.glyphs.iter().any(|g| g.w != TINY_W || g.h != TINY_H);
            if bad_dim {
                issues.push(Issue::new(
                    IssueCode::SpareTableDims,
                    format!(
                        "Digit table {ti} is not used by any element but is not a tiny {TINY_W}x{TINY_H} spare font."
                    ),
                ));
            }
        }
    }

    // --- preview ---
    {
        let p = &parsed.preview;
        let mut bad = false;
        if parsed.thumb_w as u32 != THUMB_W || parsed.thumb_h as u32 != THUMB_H {
            issues.push(Issue::new(
                IssueCode::PreviewBad,
                format!(
                    "Header thumbnail size is {}x{}; expected {THUMB_W}x{THUMB_H}.",
                    parsed.thumb_w, parsed.thumb_h
                ),
            ));
            bad = true;
        }
        if p.width as u32 != THUMB_W || p.height as u32 != THUMB_H {
            issues.push(Issue::new(
                IssueCode::PreviewBad,
                format!(
                    "The preview image decodes to {}x{}; expected {THUMB_W}x{THUMB_H}.",
                    p.width, p.height
                ),
            ));
            bad = true;
        }
        if p.pixels.iter().any(|px| px.a != 0xFF) {
            issues.push(Issue::new(
                IssueCode::PreviewBad,
                "The preview image contains transparent pixels; it must be opaque.",
            ));
            bad = true;
        }
        if p.consumed >= MAX_IMAGE_BLOB {
            issues.push(Issue::new(
                IssueCode::PreviewBad,
                format!(
                    "The preview image is {} bytes; the limit is 65,535.",
                    p.consumed
                ),
            ));
            bad = true;
        }
        let _ = bad;
    }

    // --- trailing bytes ---
    let preview_end = parsed.preview_off + parsed.preview.consumed;
    if preview_end > len {
        // parse_pack would already have failed to decode, but be defensive.
        issues.push(Issue::new(
            IssueCode::TrailingBytes,
            "The preview image extends past the end of the file.",
        ));
    } else {
        let leftover = len - preview_end;
        if leftover > 3 || bytes[preview_end..].iter().any(|b| *b != 0) {
            issues.push(Issue::new(
                IssueCode::TrailingBytes,
                format!(
                    "There are {leftover} unexpected byte(s) after the preview image (only up to 3 zero padding bytes are allowed)."
                ),
            ));
        }
    }

    issues
}

/// Convenience wrapper: `Ok(())` when the pack is valid.
pub fn assert_valid_old_v3(bytes: &[u8]) -> Result<(), Vec<Issue>> {
    let issues = validate_old_v3(bytes);
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

/// Format a parse error for tools.
pub fn describe_validation(issues: &[Issue]) -> String {
    issues
        .iter()
        .map(|i| format!("[{}] {}", i.code.as_str(), i))
        .collect::<Vec<_>>()
        .join("\n")
}

#[allow(dead_code)]
fn _image_error_is_used(_: ImageError) {}
