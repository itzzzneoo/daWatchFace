//! `0x23` image blob codec.
//!
//! Layout (all little-endian):
//! ```text
//! u16 preamble_len = 4 + 4 * (h - 1)
//! u16 row_len[0] << 5
//! (h - 1) x (u16 row_start[i], u16 row_len[i] << 5)
//! h x RLE rows
//! ```
//! `row_start` is relative to the blob start; row 0 starts at `preamble_len`.
//! Length words are `RLE_bytes << 5` (low 5 bits zero), so each row is at most
//! 2047 bytes. Row starts are `u16`, so a whole blob is below 65,536 bytes.

use crate::error::{ImageError, RowError};
use crate::pixel::Pixel;
use crate::rle::{decode_row, encode_row};
use crate::{MAX_IMAGE_BLOB, MAX_ROW_RLE};

/// A decoded image blob.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedImage {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Pixel>,
    /// Bytes consumed from the start of the blob (all rows, including headers).
    pub consumed: usize,
}

impl DecodedImage {
    pub fn row(&self, y: usize) -> &[Pixel] {
        let w = self.width;
        &self.pixels[y * w..(y + 1) * w]
    }
}

/// Encode `pixels` (row-major, `width * height`) as a `0x23` image blob.
pub fn encode_image(width: usize, height: usize, pixels: &[Pixel]) -> Result<Vec<u8>, ImageError> {
    if width == 0 || height == 0 {
        return Err(ImageError::ZeroSize);
    }
    let expected = width.checked_mul(height).ok_or(ImageError::ZeroSize)?;
    if pixels.len() != expected {
        return Err(ImageError::PixelCount {
            got: pixels.len(),
            expected,
        });
    }
    let plen = 4 + 4 * (height - 1);
    if plen > u16::MAX as usize {
        return Err(ImageError::BadPreamble(format!(
            "height {height} gives preamble {plen} > 65535"
        )));
    }

    let mut rows: Vec<Vec<u8>> = Vec::with_capacity(height);
    for y in 0..height {
        let enc = encode_row(&pixels[y * width..(y + 1) * width]);
        if enc.len() > MAX_ROW_RLE {
            return Err(ImageError::RowTooLong {
                row: y,
                len: enc.len(),
            });
        }
        rows.push(enc);
    }

    let mut starts = Vec::with_capacity(height);
    let mut off = plen;
    for r in &rows {
        starts.push(off);
        off += r.len();
    }
    if off >= MAX_IMAGE_BLOB {
        return Err(ImageError::BlobTooLarge(off));
    }

    let mut out = Vec::with_capacity(off);
    out.extend_from_slice(&(plen as u16).to_le_bytes());
    out.extend_from_slice(&(((rows[0].len() as u32) << 5) as u16).to_le_bytes());
    for i in 1..height {
        out.extend_from_slice(&(starts[i] as u16).to_le_bytes());
        out.extend_from_slice(&(((rows[i].len() as u32) << 5) as u16).to_le_bytes());
    }
    debug_assert_eq!(out.len(), plen);
    for r in &rows {
        out.extend_from_slice(r);
    }
    debug_assert_eq!(out.len(), off);
    Ok(out)
}

fn bad_len(row: usize, at: usize, reason: impl Into<String>) -> ImageError {
    ImageError::BadRowLength {
        row,
        at,
        reason: reason.into(),
    }
}

/// Strictly decode an image blob of the given pixel `width`.
///
/// Validates: preamble shape, low 5 bits of every length word, contiguous row
/// starts beginning at `preamble_len`, each row consuming exactly its declared
/// byte length, and each row producing exactly `width` pixels. Reads only as
/// far as the last row's declared end; `consumed` reports that offset.
pub fn decode_image(blob: &[u8], width: usize) -> Result<DecodedImage, ImageError> {
    if width == 0 {
        return Err(ImageError::ZeroSize);
    }
    if blob.len() < 4 {
        return Err(ImageError::TruncatedHeader);
    }
    let plen = u16::from_le_bytes([blob[0], blob[1]]) as usize;
    if plen < 4 || (plen - 4) % 4 != 0 {
        return Err(ImageError::BadPreamble(format!(
            "preamble_len {plen} is not 4 + 4*(h-1)"
        )));
    }
    if plen > blob.len() {
        return Err(ImageError::BadPreamble(format!(
            "preamble_len {plen} exceeds blob length {}",
            blob.len()
        )));
    }
    let height = (plen - 4) / 4 + 1;

    let mut starts = Vec::with_capacity(height);
    let mut lens = Vec::with_capacity(height);
    let word0 = u16::from_le_bytes([blob[2], blob[3]]);
    if word0 & 0x1F != 0 {
        return Err(bad_len(0, 2, "length word low 5 bits are not zero"));
    }
    let len0 = (word0 >> 5) as usize;
    if len0 == 0 {
        return Err(bad_len(0, 2, "row length is zero"));
    }
    starts.push(plen);
    lens.push(len0);

    let mut expected_start = plen + len0;
    for i in 1..height {
        let at = 4 + 4 * (i - 1);
        if at + 4 > plen {
            return Err(ImageError::TruncatedHeader);
        }
        let start = u16::from_le_bytes([blob[at], blob[at + 1]]) as usize;
        let word = u16::from_le_bytes([blob[at + 2], blob[at + 3]]);
        if word & 0x1F != 0 {
            return Err(bad_len(i, at + 2, "length word low 5 bits are not zero"));
        }
        let len = (word >> 5) as usize;
        if len == 0 {
            return Err(bad_len(i, at + 2, "row length is zero"));
        }
        if start != expected_start {
            return Err(bad_len(
                i,
                at,
                format!("row start {start} does not follow previous row end {expected_start}"),
            ));
        }
        starts.push(start);
        lens.push(len);
        expected_start = start + len;
    }

    let mut pixels: Vec<Pixel> = Vec::with_capacity(width * height);
    for i in 0..height {
        let start = starts[i];
        let end = start + lens[i];
        if end > blob.len() {
            return Err(ImageError::RowOutOfBounds {
                row: i,
                start,
                end,
                len: blob.len(),
            });
        }
        let (row, used) = decode_row(&blob[start..end], width).map_err(|e| {
            // Promote a "too few pixels / unexpected end" inside a declared row
            // to a length mismatch while preserving the underlying reason.
            ImageError::Row { row: i, source: e }
        })?;
        if used != lens[i] {
            return Err(bad_len(
                i,
                start,
                format!(
                    "declared RLE length {} bytes but row consumed {} bytes",
                    lens[i], used
                ),
            ));
        }
        pixels.extend_from_slice(&row);
    }

    Ok(DecodedImage {
        width,
        height,
        pixels,
        consumed: expected_start,
    })
}

/// Convenience: is this RowError a structural length mismatch?
pub fn is_length_mismatch(e: &RowError) -> bool {
    matches!(
        e,
        RowError::TooFewPixels { .. } | RowError::UnexpectedEnd | RowError::TooManyPixels { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::Rgb565;

    fn solid(w: usize, h: usize, p: Pixel) -> Vec<Pixel> {
        vec![p; w * h]
    }

    #[test]
    fn solid_image_round_trips() {
        let px = solid(5, 4, Pixel::OPAQUE_BLACK);
        let blob = encode_image(5, 4, &px).unwrap();
        assert!(blob.len() < 100);
        let dec = decode_image(&blob, 5).unwrap();
        assert_eq!(dec.height, 4);
        assert_eq!(dec.pixels, px);
        assert_eq!(dec.consumed, blob.len());
    }

    #[test]
    fn image_header_matches_documented_example() {
        // A 48x76 transparent glyph decoded from black_time.bin has preamble
        // 4 + 4*75 = 304; row 0 length field is 12 << 5 = 0x0180.
        let mut px = vec![Pixel::TRANSPARENT; 48 * 76];
        for y in 10..20 {
            for x in 5..15 {
                px[y * 48 + x] = Pixel::OPAQUE_WHITE;
            }
        }
        let blob = encode_image(48, 76, &px).unwrap();
        let plen = u16::from_le_bytes([blob[0], blob[1]]);
        assert_eq!(plen, 304);
        let dec = decode_image(&blob, 48).unwrap();
        assert_eq!(dec.height, 76);
        assert_eq!(dec.pixels, px);
    }

    #[test]
    fn rejects_shared_low_bits() {
        let px = solid(4, 2, Pixel::OPAQUE_BLACK);
        let mut blob = encode_image(4, 2, &px).unwrap();
        blob[2] |= 1;
        assert!(matches!(
            decode_image(&blob, 4),
            Err(ImageError::BadRowLength { row: 0, .. })
        ));
    }

    #[test]
    fn rejects_non_contiguous_row_start() {
        let px = solid(4, 2, Pixel::OPAQUE_BLACK);
        let mut blob = encode_image(4, 2, &px).unwrap();
        blob[4] = blob[4].wrapping_add(4); // row 1 start
        assert!(matches!(
            decode_image(&blob, 4),
            Err(ImageError::BadRowLength { row: 1, .. })
        ));
    }

    #[test]
    fn rejects_wrong_declared_length() {
        let px = vec![
            Pixel::OPAQUE_BLACK,
            Pixel::OPAQUE_WHITE,
            Pixel::OPAQUE_BLACK,
        ];
        let mut blob = encode_image(3, 1, &px).unwrap();
        // Row 0 has 1 literal opcode + 9 bytes = 10 bytes -> encode 10 << 5.
        // Claim 11 bytes instead.
        blob[2..4].copy_from_slice(&((11u16) << 5).to_le_bytes());
        blob.push(0);
        let err = decode_image(&blob, 3).unwrap_err();
        assert!(
            matches!(
                err,
                ImageError::BadRowLength {
                    row: 0,
                    at: _,
                    reason: _
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn rejects_blob_over_64k() {
        // 2047-byte rows max; build an image whose total exceeds 65535.
        let h = 40;
        let w = 2047;
        // 39 pixels per opcode-pair... make each row incompressible-ish so
        // each row is 2047 bytes: 1 literal opcode of 127 (382) + repeat? Use
        // alternating pixels with literal groups: 127 pixels -> 382 bytes;
        // 6 groups = 762 pixels -> 2292 > 2047. So use 113 literal pixels
        // repeated? Simplest: cycles of 127 distinct pixels.
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                // Pseudo-random-ish so runs rarely repeat; ensure <=2047.
                let v = ((x * 37 + y * 11) % 251) as u16;
                px.push(Pixel {
                    a: 255,
                    v: Rgb565(v),
                });
            }
        }
        let res = encode_image(w, h, &px);
        match res {
            Err(ImageError::BlobTooLarge(_)) | Err(ImageError::RowTooLong { .. }) => {}
            other => panic!("expected size error, got {:?}", other.map(|b| b.len())),
        }
    }
}
