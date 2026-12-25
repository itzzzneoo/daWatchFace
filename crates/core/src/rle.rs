//! Row RLE codec for `0x23` image blobs.
//!
//! Each row is a sequence of opcodes:
//! * `c & 0x80`: repeat the next 3-byte pixel `c & 0x7F` times.
//! * otherwise: `c` literal 3-byte pixels follow.
//!
//! The encoder follows the reference pack generator's row rules so generated
//! packs match the golden test vector.

use crate::error::RowError;
use crate::pixel::Pixel;

fn push_pixel(out: &mut Vec<u8>, p: Pixel) {
    out.push(p.a);
    let v = p.v.0;
    out.push((v >> 8) as u8);
    out.push((v & 0xFF) as u8);
}

/// Encode one row of pixels (canonical greedy scheme).
pub fn encode_row(px: &[Pixel]) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.len());
    let n = px.len();
    let mut i = 0usize;
    while i < n {
        let mut j = i + 1;
        while j < n && px[j] == px[i] && (j - i) < 127 {
            j += 1;
        }
        if j - i >= 2 {
            out.push(0x80 | ((j - i) as u8));
            push_pixel(&mut out, px[i]);
            i = j;
        } else {
            let mut vals: Vec<Pixel> = Vec::new();
            while i < n && (i + 1 >= n || px[i] != px[i + 1]) && vals.len() < 127 {
                vals.push(px[i]);
                i += 1;
            }
            out.push(vals.len() as u8);
            for p in vals {
                push_pixel(&mut out, p);
            }
        }
    }
    out
}

/// Decode one row, expecting exactly `expected_px` pixels. Returns the pixels
/// and the number of input bytes consumed.
pub fn decode_row(bytes: &[u8], expected_px: usize) -> Result<(Vec<Pixel>, usize), RowError> {
    let mut out: Vec<Pixel> = Vec::with_capacity(expected_px);
    let mut p = 0usize;
    while out.len() < expected_px {
        if p >= bytes.len() {
            return Err(RowError::UnexpectedEnd);
        }
        let c = bytes[p];
        p += 1;
        if c & 0x80 != 0 {
            let r = (c & 0x7F) as usize;
            if r == 0 {
                return Err(RowError::ZeroOpcode(p - 1));
            }
            if p + 3 > bytes.len() {
                return Err(RowError::UnexpectedEnd);
            }
            let px = Pixel {
                a: bytes[p],
                v: crate::pixel::Rgb565(((bytes[p + 1] as u16) << 8) | bytes[p + 2] as u16),
            };
            p += 3;
            if out.len() + r > expected_px {
                return Err(RowError::TooManyPixels {
                    expected: expected_px,
                });
            }
            out.extend(std::iter::repeat_n(px, r));
        } else {
            let n = c as usize;
            if n == 0 {
                return Err(RowError::ZeroOpcode(p - 1));
            }
            if p + n * 3 > bytes.len() {
                return Err(RowError::UnexpectedEnd);
            }
            if out.len() + n > expected_px {
                return Err(RowError::TooManyPixels {
                    expected: expected_px,
                });
            }
            for _ in 0..n {
                out.push(Pixel {
                    a: bytes[p],
                    v: crate::pixel::Rgb565(((bytes[p + 1] as u16) << 8) | bytes[p + 2] as u16),
                });
                p += 3;
            }
        }
    }
    Ok((out, p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::Rgb565;

    fn px(a: u8, v: u16) -> Pixel {
        Pixel { a, v: Rgb565(v) }
    }

    #[test]
    fn single_pixel_is_one_literal() {
        let row = [px(255, 0x1234)];
        let enc = encode_row(&row);
        assert_eq!(enc, vec![1, 255, 0x12, 0x34]);
        let (dec, used) = decode_row(&enc, 1).unwrap();
        assert_eq!(dec, row);
        assert_eq!(used, enc.len());
    }

    #[test]
    fn two_equal_pixels_become_repeat() {
        let row = [px(255, 1), px(255, 1)];
        let enc = encode_row(&row);
        assert_eq!(enc, vec![0x82, 255, 0x00, 0x01]);
        let (dec, used) = decode_row(&enc, 2).unwrap();
        assert_eq!(dec, row);
        assert_eq!(used, 4);
    }

    #[test]
    fn runs_longer_than_127_are_split() {
        let row = vec![px(255, 7); 300];
        let enc = encode_row(&row);
        // 127 + 127 + 46
        assert_eq!(enc[0], 0x80 | 127);
        assert_eq!(enc[4], 0x80 | 127);
        assert_eq!(enc[8], 0x80 | 46);
        assert_eq!(enc.len(), 12);
        let (dec, used) = decode_row(&enc, 300).unwrap();
        assert_eq!(dec, row);
        assert_eq!(used, 12);
    }

    #[test]
    fn mixed_row_round_trips() {
        let mut row = Vec::new();
        row.extend(std::iter::repeat_n(px(255, 10), 3));
        row.push(px(255, 20));
        row.push(px(120, 30));
        row.extend(std::iter::repeat_n(px(0, 0), 5));
        row.push(px(200, 40));
        let enc = encode_row(&row);
        let (dec, used) = decode_row(&enc, row.len()).unwrap();
        assert_eq!(dec, row);
        assert_eq!(used, enc.len());
    }

    #[test]
    fn zero_opcode_is_rejected() {
        assert_eq!(
            decode_row(&[0x80, 1, 2, 3], 1),
            Err(RowError::ZeroOpcode(0))
        );
        assert_eq!(
            decode_row(&[0x00, 1, 2, 3], 1),
            Err(RowError::ZeroOpcode(0))
        );
    }

    #[test]
    fn truncated_input_is_rejected() {
        assert_eq!(decode_row(&[0x82, 255, 0], 2), Err(RowError::UnexpectedEnd));
        assert_eq!(decode_row(&[2, 255, 0, 1], 2), Err(RowError::UnexpectedEnd));
    }

    #[test]
    fn overflowing_row_is_rejected() {
        assert_eq!(
            decode_row(&[0x83, 1, 2, 3], 2),
            Err(RowError::TooManyPixels { expected: 2 })
        );
    }
}
