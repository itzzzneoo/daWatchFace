//! Background image pipeline.
//!
//! Decode (auto-orient) → composite alpha over the fallback colour → fit
//! (cover crop around a focal point, or stretch) with Lanczos3 → darken →
//! Gaussian blur → median-cut palette quantisation (5-bit histogram) →
//! Floyd–Steinberg dither → RGB565 → RLE image blob.
//!
//! The pipeline is deterministic for the same source bytes and parameters.
//! It is behaviourally equivalent to the Material You reference recipe, not
//! bit-identical to Pillow's quantiser.

use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage, imageops::FilterType};
use serde::{Deserialize, Serialize};

use crate::error::{BackgroundError, ImageError};
use crate::image_blob::encode_image;
use crate::pixel::{Pixel, Rgb565};
use crate::{CANVAS_H, CANVAS_W, MAX_IMAGE_BLOB};

/// Largest accepted source dimension (px) on either axis.
pub const MAX_SOURCE_DIM: u32 = 12_000;
/// Largest accepted source pixel count.
pub const MAX_SOURCE_PIXELS: u64 = 80_000_000;
/// Darken blend target colour (Material You recipe).
pub const DARKEN_TINT: [u8; 3] = [3, 5, 8];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FitMode {
    #[default]
    Cover,
    Stretch,
}

/// Parameters controlling background processing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackgroundParams {
    pub fit: FitMode,
    pub focal: [f32; 2],
    pub blur_sigma: f32,
    pub darken: f32,
    pub colours: u8,
    pub dither: bool,
    pub fallback: [u8; 3],
}

impl Default for BackgroundParams {
    fn default() -> Self {
        Self {
            fit: FitMode::Cover,
            focal: [0.5, 0.5],
            blur_sigma: 0.0,
            darken: 0.0,
            colours: 24,
            // Off by default: the verified Material You reference recipe
            // (Pillow MEDIANCUT) produces no dither noise, and genuine
            // Floyd–Steinberg noise typically doubles or triples the RLE
            // size, pushing photo backgrounds over the 64 KiB blob limit.
            dither: false,
            fallback: [0, 0, 0],
        }
    }
}

/// Result of processing a background, including the encoded blob when it fits.
#[derive(Debug, Clone)]
pub struct ProcessedBackground {
    /// 240 × 296 opaque RGB565 pixels (row-major).
    pub pixels: Vec<Pixel>,
    /// 240 × 296 RGB8 expanded from `pixels` (what the canvas shows).
    pub rgb: Vec<u8>,
    /// Encoded `0x23` image blob, or `None` when it exceeds the budget.
    pub blob: Option<Vec<u8>>,
    /// Why encoding failed, when it did.
    pub encode_error: Option<BackgroundError>,
    /// Longest encoded row in bytes (when encoding succeeded).
    pub max_row_len: usize,
}

impl ProcessedBackground {
    pub fn fits(&self) -> bool {
        self.blob.is_some()
    }

    pub fn blob_len(&self) -> usize {
        self.blob.as_ref().map(|b| b.len()).unwrap_or(0)
    }
}

/// Decode an image from bytes with format sniffing, a safety limit and EXIF
/// orientation applied. Returns RGBA8.
pub fn decode_source(bytes: &[u8]) -> Result<image::RgbaImage, BackgroundError> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| BackgroundError::Decode(e.to_string()))?;
    let mut reader = reader;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_DIM);
    limits.max_image_height = Some(MAX_SOURCE_DIM);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);

    let mut decoder = reader
        .into_decoder()
        .map_err(|e| BackgroundError::Decode(e.to_string()))?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 {
        return Err(BackgroundError::Decode("image has zero size".to_string()));
    }
    if w > MAX_SOURCE_DIM
        || h > MAX_SOURCE_DIM
        || (w as u64).saturating_mul(h as u64) > MAX_SOURCE_PIXELS
    {
        return Err(BackgroundError::TooLarge);
    }
    let orientation = decoder
        .orientation()
        .map_err(|e| BackgroundError::Decode(format!("could not read orientation: {e}")))?;
    let mut img =
        DynamicImage::from_decoder(decoder).map_err(|e| BackgroundError::Decode(e.to_string()))?;
    img.apply_orientation(orientation);
    Ok(img.to_rgba8())
}

/// Convert a processed pixel buffer to expanded RGB8.
pub fn pixels_to_rgb(pixels: &[Pixel]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(pixels.len() * 3);
    for p in pixels {
        rgb.extend_from_slice(&p.v.to_rgb8());
    }
    rgb
}

fn solid_canvas(rgb: [u8; 3]) -> RgbImage {
    RgbImage::from_pixel(CANVAS_W, CANVAS_H, image::Rgb(rgb))
}

/// Composite RGBA over the fallback colour, producing an RGB8 base image.
fn composite_over_fallback(src: &image::RgbaImage, fallback: [u8; 3]) -> RgbImage {
    let (w, h) = src.dimensions();
    let mut out = RgbImage::new(w, h);
    for (x, y, p) in src.enumerate_pixels() {
        let a = p[3] as u32;
        let inv = 255 - a;
        let r = (p[0] as u32 * a + fallback[0] as u32 * inv + 127) / 255;
        let g = (p[1] as u32 * a + fallback[1] as u32 * inv + 127) / 255;
        let b = (p[2] as u32 * a + fallback[2] as u32 * inv + 127) / 255;
        out.put_pixel(x, y, image::Rgb([r as u8, g as u8, b as u8]));
    }
    out
}

/// Cover crop rectangle `(x, y, w, h)` in source pixels for the 240:296 aspect
/// around a focal point in normalised source coordinates.
pub fn cover_crop(iw: u32, ih: u32, focal: [f32; 2]) -> (u32, u32, u32, u32) {
    let target = CANVAS_W as f32 / CANVAS_H as f32;
    let iw_f = iw as f32;
    let ih_f = ih as f32;
    let (cw_f, ch_f) = if iw_f / ih_f > target {
        // Wider than the target: full height, crop the width.
        (ih_f * target, ih_f)
    } else {
        // Taller than the target: full width, crop the height.
        (iw_f, iw_f / target)
    };
    let cw = (cw_f.round() as u32).clamp(1, iw);
    let ch = (ch_f.round() as u32).clamp(1, ih);
    let fx = focal[0].clamp(0.0, 1.0);
    let fy = focal[1].clamp(0.0, 1.0);
    let max_x = (iw - cw) as f32;
    let max_y = (ih - ch) as f32;
    let x0 = (fx * iw_f - cw as f32 / 2.0).round().clamp(0.0, max_x) as u32;
    let y0 = (fy * ih_f - ch as f32 / 2.0).round().clamp(0.0, max_y) as u32;
    (x0, y0, cw, ch)
}

fn fit_canvas(src: Option<&image::RgbaImage>, params: &BackgroundParams) -> RgbImage {
    let Some(src) = src else {
        return solid_canvas(params.fallback);
    };
    let base = composite_over_fallback(src, params.fallback);
    let (iw, ih) = base.dimensions();
    match params.fit {
        FitMode::Stretch => {
            image::imageops::resize(&base, CANVAS_W, CANVAS_H, FilterType::Lanczos3)
        }
        FitMode::Cover => {
            let (x0, y0, cw, ch) = cover_crop(iw, ih, params.focal);
            let cropped = image::imageops::crop_imm(&base, x0, y0, cw, ch).to_image();
            image::imageops::resize(&cropped, CANVAS_W, CANVAS_H, FilterType::Lanczos3)
        }
    }
}

fn darken(img: &RgbImage, amount: f32) -> RgbImage {
    let d = amount.clamp(0.0, 0.9);
    if d <= 0.0 {
        return img.clone();
    }
    let mut out = img.clone();
    let inv = 1.0 - d;
    for p in out.pixels_mut() {
        for c in 0..3 {
            let v = p[c] as f32 * inv + DARKEN_TINT[c] as f32 * d;
            p[c] = v.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn blur(img: &RgbImage, sigma: f32) -> RgbImage {
    if sigma <= 0.05 {
        return img.clone();
    }
    image::imageops::blur(img, sigma.clamp(0.0, 32.0))
}

// ------------------------------------------------------------------ quantise

#[derive(Clone, Copy, Debug)]
struct HistBin {
    /// 5-bit coordinates.
    c: [u8; 3],
    count: u64,
    sums: [u64; 3],
}

fn build_histogram(img: &RgbImage) -> Vec<HistBin> {
    let mut bins: Vec<Option<HistBin>> = vec![None; 32 * 32 * 32];
    for p in img.pixels() {
        let r = p[0] as usize;
        let g = p[1] as usize;
        let b = p[2] as usize;
        let key = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
        let entry = bins[key].get_or_insert(HistBin {
            c: [(r >> 3) as u8, (g >> 3) as u8, (b >> 3) as u8],
            count: 0,
            sums: [0, 0, 0],
        });
        entry.count += 1;
        entry.sums[0] += r as u64;
        entry.sums[1] += g as u64;
        entry.sums[2] += b as u64;
    }
    bins.into_iter().flatten().collect()
}

#[derive(Clone)]
struct ColorBox {
    bins: Vec<HistBin>,
}

impl ColorBox {
    fn count(&self) -> u64 {
        self.bins.iter().map(|b| b.count).sum()
    }

    fn ranges(&self) -> [u8; 3] {
        let mut lo = [255u8; 3];
        let mut hi = [0u8; 3];
        for b in &self.bins {
            for c in 0..3 {
                lo[c] = lo[c].min(b.c[c]);
                hi[c] = hi[c].max(b.c[c]);
            }
        }
        [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]
    }

    fn max_range(&self) -> u8 {
        *self.ranges().iter().max().unwrap_or(&0)
    }

    fn color(&self) -> [u8; 3] {
        let mut count = 0u64;
        let mut sums = [0u64; 3];
        for b in &self.bins {
            count += b.count;
            for c in 0..3 {
                sums[c] += b.sums[c];
            }
        }
        if count == 0 {
            return [0, 0, 0];
        }
        [
            ((sums[0] + count / 2) / count) as u8,
            ((sums[1] + count / 2) / count) as u8,
            ((sums[2] + count / 2) / count) as u8,
        ]
    }
}

fn split_box(mut b: ColorBox) -> (ColorBox, ColorBox) {
    let ranges = b.ranges();
    // Widest channel; ties prefer R then G then B.
    let mut ch = 0usize;
    for c in 1..3 {
        if ranges[c] > ranges[ch] {
            ch = c;
        }
    }
    let c1 = (ch + 1) % 3;
    let c2 = (ch + 2) % 3;
    b.bins.sort_by_key(|h| (h.c[ch], h.c[c1], h.c[c2]));

    let total = b.count();
    let mut acc = 0u64;
    let mut split = 1usize;
    for (i, bin) in b
        .bins
        .iter()
        .enumerate()
        .take(b.bins.len().saturating_sub(1))
    {
        acc += bin.count;
        split = i + 1;
        if acc * 2 >= total {
            break;
        }
    }
    let right = b.bins.split_off(split);
    (b, ColorBox { bins: right })
}

/// Median-cut palette from precomputed histogram bins.
fn median_cut(bins: Vec<HistBin>, colours: usize) -> Vec<[u8; 3]> {
    let n = colours.clamp(2, 64);
    if bins.is_empty() {
        return vec![[0, 0, 0]];
    }
    let mut boxes = vec![ColorBox { bins }];
    while boxes.len() < n {
        // Pick the splittable box with the largest channel range; break ties
        // by population, then by earlier position.
        let mut best: Option<(usize, (u8, u64))> = None;
        for (i, b) in boxes.iter().enumerate() {
            if b.bins.len() < 2 {
                continue;
            }
            let range = b.max_range();
            if range == 0 {
                continue;
            }
            let score = (range, b.count());
            if best.is_none_or(|(_, s)| score > s) {
                best = Some((i, score));
            }
        }
        let Some((i, _)) = best else {
            break;
        };
        let b = boxes.swap_remove(i);
        let (left, right) = split_box(b);
        boxes.push(left);
        boxes.push(right);
    }
    let mut palette: Vec<[u8; 3]> = boxes.iter().map(|b| b.color()).collect();
    palette.sort_unstable();
    palette.dedup();
    if palette.is_empty() {
        palette.push([0, 0, 0]);
    }
    palette
}

#[inline]
fn nearest_colour(palette: &[[u8; 3]], r: i32, g: i32, b: i32) -> usize {
    let mut best = 0usize;
    let mut best_d = i32::MAX;
    for (i, p) in palette.iter().enumerate() {
        let dr = r - p[0] as i32;
        let dg = g - p[1] as i32;
        let db = b - p[2] as i32;
        let d = dr * dr + dg * dg + db * db;
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

/// Map the image to `palette`, optionally with Floyd–Steinberg dithering.
/// Returns RGB8 pixels (palette colours only).
fn map_to_palette(img: &RgbImage, palette: &[[u8; 3]], dither: bool) -> Vec<u8> {
    let w = CANVAS_W as usize;
    let h = CANVAS_H as usize;
    let mut out = vec![0u8; w * h * 3];
    if !dither {
        for (i, p) in img.pixels().enumerate() {
            let k = nearest_colour(palette, p[0] as i32, p[1] as i32, p[2] as i32);
            out[i * 3..i * 3 + 3].copy_from_slice(&palette[k]);
        }
        return out;
    }

    let mut buf = vec![0f32; w * h * 3];
    for (i, p) in img.pixels().enumerate() {
        buf[i * 3] = p[0] as f32;
        buf[i * 3 + 1] = p[1] as f32;
        buf[i * 3 + 2] = p[2] as f32;
    }

    let add_err = |buf: &mut [f32], idx: usize, err: [f32; 3], f: f32| {
        buf[idx * 3] += err[0] * f;
        buf[idx * 3 + 1] += err[1] * f;
        buf[idx * 3 + 2] += err[2] * f;
    };

    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let r = buf[i * 3].clamp(0.0, 255.0);
            let g = buf[i * 3 + 1].clamp(0.0, 255.0);
            let b = buf[i * 3 + 2].clamp(0.0, 255.0);
            let k = nearest_colour(
                palette,
                r.round() as i32,
                g.round() as i32,
                b.round() as i32,
            );
            let p = palette[k];
            out[i * 3] = p[0];
            out[i * 3 + 1] = p[1];
            out[i * 3 + 2] = p[2];
            let err = [r - p[0] as f32, g - p[1] as f32, b - p[2] as f32];

            if x + 1 < w {
                add_err(&mut buf, i + 1, err, 7.0 / 16.0);
            }
            if y + 1 < h {
                if x > 0 {
                    add_err(&mut buf, i + w - 1, err, 3.0 / 16.0);
                }
                add_err(&mut buf, i + w, err, 5.0 / 16.0);
                if x + 1 < w {
                    add_err(&mut buf, i + w + 1, err, 1.0 / 16.0);
                }
            }
        }
    }
    out
}

/// Quantise an RGB8 image to `colours` palette entries (with optional dither).
/// Returns the mapped RGB8 image and the palette.
pub fn quantise_rgb(img: &RgbImage, colours: u8, dither: bool) -> (Vec<u8>, Vec<[u8; 3]>) {
    let hist = build_histogram(img);
    let palette = median_cut(hist, colours as usize);
    let mapped = map_to_palette(img, &palette, dither);
    (mapped, palette)
}

/// Run the whole background pipeline (without encoding).
///
/// Returns RGB8 pixels at 240 × 296 after quantisation (or a solid fallback
/// when `src` is `None`).
pub fn render_background_rgb(src: Option<&image::RgbaImage>, params: &BackgroundParams) -> Vec<u8> {
    let fitted = fit_canvas(src, params);
    let darkened = darken(&fitted, params.darken);
    let blurred = blur(&darkened, params.blur_sigma);
    let (mapped, _palette) = quantise_rgb(&blurred, params.colours, params.dither);
    mapped
}

fn encode_pixels(rgb: &[u8]) -> (Vec<Pixel>, Result<Vec<u8>, BackgroundError>) {
    let mut pixels = Vec::with_capacity((CANVAS_W * CANVAS_H) as usize);
    for chunk in rgb.as_chunks::<3>().0 {
        pixels.push(Pixel {
            a: 0xFF,
            v: Rgb565::from_rgb8(chunk[0], chunk[1], chunk[2]),
        });
    }
    let res = encode_image(CANVAS_W as usize, CANVAS_H as usize, &pixels).map_err(|e| match e {
        ImageError::RowTooLong { row, len } => BackgroundError::RowTooLong { row, len },
        ImageError::BlobTooLarge(size) => BackgroundError::TooLargeForWatch { size },
        other => BackgroundError::Image(other),
    });
    (pixels, res)
}

/// Process and encode a background image.
pub fn process_background(
    src: Option<&image::RgbaImage>,
    params: &BackgroundParams,
) -> ProcessedBackground {
    let rgb = render_background_rgb(src, params);
    let (pixels, res) = encode_pixels(&rgb);
    let expanded = pixels_to_rgb(&pixels);
    let (blob, encode_error, max_row_len) = match res {
        Ok(blob) => {
            let max_row = (0..CANVAS_H as usize)
                .map(|y| {
                    crate::rle::encode_row(
                        &pixels[y * CANVAS_W as usize..(y + 1) * CANVAS_W as usize],
                    )
                    .len()
                })
                .max()
                .unwrap_or(0);
            (Some(blob), None, max_row)
        }
        Err(e) => (None, Some(e), 0),
    };
    debug_assert!(blob.as_ref().is_none_or(|b| b.len() < MAX_IMAGE_BLOB));
    ProcessedBackground {
        pixels,
        rgb: expanded,
        blob,
        encode_error,
        max_row_len,
    }
}

/// Search for settings that fit the background budget.
///
/// Order: (1) raise blur toward 32 px in 2 px steps keeping the current
/// colours; (2) lower colours through 24 → 16 → 12 → 8 at the current blur;
/// (3) for each of those reduced colour counts, raise blur toward 32 px in
/// 1 px steps; (4) if dithering is on and nothing fit, turn dithering off and
/// repeat the search. Returns the first parameter set whose blob fits.
pub fn auto_fit(
    src: Option<&image::RgbaImage>,
    params: &BackgroundParams,
) -> Option<BackgroundParams> {
    if let Some(found) = search_once(src, params) {
        return Some(found);
    }
    if params.dither {
        let base = BackgroundParams {
            dither: false,
            ..*params
        };
        return search_once(src, &base);
    }
    None
}

fn search_once(
    src: Option<&image::RgbaImage>,
    params: &BackgroundParams,
) -> Option<BackgroundParams> {
    let fits = |p: &BackgroundParams| -> bool {
        // A cheap pre-check would need re-running the pipeline; just run it.
        let rgb = render_background_rgb(src, p);
        let (pixels, res) = encode_pixels(&rgb);
        let _ = pixels;
        res.is_ok()
    };

    let start_blur = params.blur_sigma.clamp(0.0, 32.0);
    let start_colours = params.colours.clamp(2, 64);

    // Phase 1: blur upward in 2 px steps.
    let mut blur = (start_blur + 2.0).min(32.0);
    while blur > start_blur + 0.01 {
        let mut p = *params;
        p.blur_sigma = blur;
        if fits(&p) {
            return Some(p);
        }
        if blur >= 32.0 {
            break;
        }
        blur = (blur + 2.0).min(32.0);
    }
    // If the starting blur was fractional (e.g. 8.5), the final step must hit
    // 32.0 exactly; covered by the min() above.

    // Phase 2: colours downward through the canonical ladder.
    let mut reduced: Vec<u8> = Vec::new();
    for c in [24u8, 16, 12, 8] {
        if c < start_colours {
            reduced.push(c);
        }
    }
    for &c in &reduced {
        let mut p = *params;
        p.colours = c;
        p.blur_sigma = start_blur;
        if fits(&p) {
            return Some(p);
        }
    }

    // Phase 3: for each reduced colour count, blur upward in 1 px steps.
    for &c in &reduced {
        let mut blur = (start_blur + 1.0).min(32.0);
        loop {
            let mut p = *params;
            p.colours = c;
            p.blur_sigma = blur;
            if fits(&p) {
                return Some(p);
            }
            if blur >= 32.0 {
                break;
            }
            blur = (blur + 1.0).min(32.0);
        }
    }
    None
}
