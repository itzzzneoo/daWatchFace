//! RGB565 colours and 3-byte-alpha pixels used by the `0x23` image codec.

/// A 16-bit RGB565 colour.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub struct Rgb565(pub u16);

impl Rgb565 {
    pub const BLACK: Self = Self(0x0000);
    pub const WHITE: Self = Self(0xFFFF);

    /// High-bit truncation used by the reference face generators.
    pub const fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self((((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3))
    }

    /// Expanded 8-bit RGB using integer division, so `0xFFFF` maps to
    /// `(255, 255, 255)`.
    pub const fn to_rgb8(self) -> [u8; 3] {
        let v = self.0;
        [
            ((((v >> 11) & 31) as u32 * 255) / 31) as u8,
            ((((v >> 5) & 63) as u32 * 255) / 63) as u8,
            ((((v & 31) as u32) * 255) / 31) as u8,
        ]
    }

    /// Parse `#RRGGBB` or `RRGGBB` (also accepts `#RGB`). Returns the RGB565
    /// value obtained from the 8-bit RGB, or `None` if malformed.
    pub fn from_hex(s: &str) -> Option<Self> {
        let h = s.trim().trim_start_matches('#');
        let (r, g, b) = match h.len() {
            6 => {
                let r = u8::from_str_radix(&h[0..2], 16).ok()?;
                let g = u8::from_str_radix(&h[2..4], 16).ok()?;
                let b = u8::from_str_radix(&h[4..6], 16).ok()?;
                (r, g, b)
            }
            3 => {
                let r = u8::from_str_radix(&h[0..1], 16).ok()?;
                let g = u8::from_str_radix(&h[1..2], 16).ok()?;
                let b = u8::from_str_radix(&h[2..3], 16).ok()?;
                (r * 17, g * 17, b * 17)
            }
            _ => return None,
        };
        Some(Self::from_rgb8(r, g, b))
    }

    /// Expanded `#RRGGBB` of the colour as actually stored.
    pub fn to_hex(self) -> String {
        let [r, g, b] = self.to_rgb8();
        format!("#{r:02X}{g:02X}{b:02X}")
    }
}

/// One pixel as stored in a `0x23` image row: 8-bit alpha plus RGB565.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Pixel {
    pub a: u8,
    pub v: Rgb565,
}

impl Pixel {
    pub const TRANSPARENT: Self = Self { a: 0, v: Rgb565(0) };
    pub const OPAQUE_BLACK: Self = Self {
        a: 0xFF,
        v: Rgb565::BLACK,
    };
    pub const OPAQUE_WHITE: Self = Self {
        a: 0xFF,
        v: Rgb565::WHITE,
    };

    pub const fn opaque(v: Rgb565) -> Self {
        Self { a: 0xFF, v }
    }
}

/// Canonical `#RRGGBB` for `#RRGGBB` / `#RGB` / bare hex, or `None`.
pub fn canonical_hex(s: &str) -> Option<String> {
    let h = s.trim().trim_start_matches('#');
    let (r, g, b) = match h.len() {
        6 => (
            u8::from_str_radix(&h[0..2], 16).ok()?,
            u8::from_str_radix(&h[2..4], 16).ok()?,
            u8::from_str_radix(&h[4..6], 16).ok()?,
        ),
        3 => (
            u8::from_str_radix(&h[0..1], 16).ok()? * 17,
            u8::from_str_radix(&h[1..2], 16).ok()? * 17,
            u8::from_str_radix(&h[2..3], 16).ok()? * 17,
        ),
        _ => return None,
    };
    Some(format!("#{r:02X}{g:02X}{b:02X}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_documented_colours() {
        // #F7F9FA decodes through RGB565 to (246, 250, 255).
        assert_eq!(
            Rgb565::from_rgb8(0xF7, 0xF9, 0xFA).to_rgb8(),
            [246, 250, 255]
        );
        assert_eq!(Rgb565::WHITE.to_rgb8(), [255, 255, 255]);
        assert_eq!(Rgb565::BLACK.to_rgb8(), [0, 0, 0]);
        assert_eq!(Rgb565::from_hex("#FFFFFF"), Some(Rgb565::WHITE));
        assert_eq!(Rgb565::from_hex("000000"), Some(Rgb565::BLACK));
        assert_eq!(Rgb565::from_hex("#fff"), Some(Rgb565::WHITE));
        assert_eq!(Rgb565::from_hex("#12345"), None);
        assert_eq!(Rgb565::from_hex("zzzzzz"), None);
    }

    #[test]
    fn truncation_matches_python_reference() {
        for (r, g, b) in [(0, 0, 0), (255, 255, 255), (128, 64, 32), (7, 3, 1)] {
            let py = (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3);
            assert_eq!(Rgb565::from_rgb8(r, g, b).0, py);
        }
    }
}
