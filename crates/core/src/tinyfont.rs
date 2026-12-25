//! Built-in tiny 8x12 seven-segment digit font for unused (spare) digit
//! tables, using the same segment geometry as the reference encoder
//! (`TINY_W`, `TINY_H`, stroke `t = 1`).

use crate::TINY_H;
use crate::TINY_W;
use crate::pixel::Pixel;

/// Inclusive rectangles for the seven segments of a `W x H` cell with stroke
/// `t` and `gap`.
fn seg_rects(w: i32, h: i32, t: i32, gap: i32) -> [(i32, i32, i32, i32); 7] {
    let mid = h / 2;
    [
        (t, w - t - 1, 0, t - 1),                     // a
        (0, t - 1, t + gap, mid - 1),                 // f
        (w - t, w - 1, t + gap, mid - 1),             // b
        (t, w - t - 1, mid - t / 2, mid + t / 2 - 1), // g
        (0, t - 1, mid, h - t - gap - 1),             // e
        (w - t, w - 1, mid, h - t - gap - 1),         // c
        (t, w - t - 1, h - t, h - 1),                 // d
    ]
}

fn segment_bit(seg: char) -> usize {
    match seg {
        'a' => 0,
        'b' => 2,
        'c' => 5,
        'd' => 6,
        'e' => 4,
        'f' => 1,
        'g' => 3,
        _ => unreachable!(),
    }
}

fn digit_segments(n: u8) -> &'static str {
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
        _ => unreachable!("digit out of range"),
    }
}

/// Pixels of digit `n` (0-9) in the tiny 8x12 cell: opaque white on
/// transparent (the OFF pixel is `(alpha = 0, rgb565 = 0)`).
pub fn tiny_digit_pixels(n: u8) -> Vec<Pixel> {
    let w = TINY_W as i32;
    let h = TINY_H as i32;
    let t = 1;
    let mut on = vec![false; (w * h) as usize];

    if n == 1 {
        let x0 = w / 2 - t / 2;
        for y in 0..h {
            for x in x0..x0 + t {
                on[(y * w + x) as usize] = true;
            }
        }
    } else {
        let rects = seg_rects(w, h, t, 2);
        for seg in digit_segments(n).chars() {
            let (x0, x1, y0, y1) = rects[segment_bit(seg)];
            for y in y0..=y1 {
                for x in x0..=x1 {
                    on[(y * w + x) as usize] = true;
                }
            }
        }
    }

    on.into_iter()
        .map(|v| {
            if v {
                Pixel::OPAQUE_WHITE
            } else {
                Pixel::TRANSPARENT
            }
        })
        .collect()
}

/// All ten tiny digit cells.
pub fn tiny_digit_set() -> [Vec<Pixel>; 10] {
    std::array::from_fn(|i| tiny_digit_pixels(i as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tiny_digit_has_opaque_pixels() {
        for n in 0..=9 {
            let px = tiny_digit_pixels(n);
            assert_eq!(px.len(), 8 * 12);
            assert!(
                px.iter().any(|p| p.a == 0xFF),
                "digit {n} is fully transparent"
            );
        }
    }

    #[test]
    fn digit_zero_uses_all_outer_segments() {
        let px = tiny_digit_pixels(0);
        let at = |x: usize, y: usize| px[y * 8 + x].a;
        // top bar (a) at y=0, x=1..=6
        assert_eq!(at(1, 0), 0xFF);
        assert_eq!(at(6, 0), 0xFF);
        // middle is empty for 0
        assert_eq!(at(4, 6), 0x00);
        // bottom bar
        assert_eq!(at(4, 11), 0xFF);
        // left/right upper verticals
        assert_eq!(at(0, 4), 0xFF);
        assert_eq!(at(7, 4), 0xFF);
    }

    #[test]
    fn digit_one_is_the_centred_bar() {
        let px = tiny_digit_pixels(1);
        for y in 0..12 {
            for x in 0..8 {
                let expected = if x == 4 { 0xFF } else { 0x00 };
                assert_eq!(px[y * 8 + x].a, expected, "({x},{y})");
            }
        }
    }

    #[test]
    fn tiny_digits_match_the_reference_geometry() {
        // With t = 1 in a 12 px tall cell the middle segment's inclusive
        // rectangle is empty (y from 6 to 5), as in the reference seven-segment
        // geometry, so 0 and 8 are identical there. Every other pair is
        // distinct.
        let set = tiny_digit_set();
        for i in 0..10 {
            for j in (i + 1)..10 {
                let same = set[i] == set[j];
                assert_eq!(same, (i, j) == (0, 8), "digits {i} and {j}");
            }
        }
        // Digit 8 has no middle bar at row 6 in the tiny font.
        assert_eq!(set[8][6 * 8 + 4].a, 0);
    }
}
