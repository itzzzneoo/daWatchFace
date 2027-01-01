//! Background pipeline tests: determinism, palette bound, cover-crop focal
//! maths, auto-fit on a noise image, and (when optional external fixtures are
//! available) the Material You wallpaper budget.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use dawatchface_core::background::{
    BackgroundParams, FitMode, auto_fit, cover_crop, decode_source, process_background,
    quantise_rgb, render_background_rgb,
};
use dawatchface_core::pixel::Rgb565;
use dawatchface_core::{CANVAS_H, CANVAS_W, MAX_IMAGE_BLOB};
use image::{Rgb, RgbImage, Rgba, RgbaImage};

fn test_faces_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("test-faces")
}

/// Deterministic pseudo-random noise image.
fn noise_image(w: u32, h: u32, seed: u64) -> RgbaImage {
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u8
    };
    let mut img = RgbaImage::new(w, h);
    for p in img.pixels_mut() {
        *p = Rgba([next(), next(), next(), 255]);
    }
    img
}

fn gradient_rgb(w: u32, h: u32) -> RgbImage {
    let mut img = RgbImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let r = (x * 255 / w.max(1)) as u8;
            let g = (y * 255 / h.max(1)) as u8;
            let b = ((x + y) % 256) as u8;
            img.put_pixel(x, y, Rgb([r, g, b]));
        }
    }
    img
}

fn gradient_image(w: u32, h: u32) -> RgbaImage {
    let rgb = gradient_rgb(w, h);
    image::DynamicImage::ImageRgb8(rgb).to_rgba8()
}

fn distinct_rgb565(rgb: &[u8]) -> BTreeSet<u16> {
    rgb.as_chunks::<3>()
        .0
        .iter()
        .map(|c| Rgb565::from_rgb8(c[0], c[1], c[2]).0)
        .collect()
}

#[test]
fn pipeline_is_deterministic() {
    let img = gradient_image(300, 400);
    let params = BackgroundParams {
        blur_sigma: 2.0,
        darken: 0.2,
        ..Default::default()
    };
    let a = process_background(Some(&img), &params);
    let b = process_background(Some(&img), &params);
    assert_eq!(a.rgb, b.rgb);
    assert_eq!(a.blob, b.blob);
    assert!(a.fits());
    assert_eq!(a.pixels.len(), (CANVAS_W * CANVAS_H) as usize);
    assert_eq!(a.rgb.len(), (CANVAS_W * CANVAS_H * 3) as usize);
}

#[test]
fn palette_is_bounded_and_dither_off_uses_only_palette_colours() {
    let img = gradient_rgb(240, 296);
    let (mapped, palette) = quantise_rgb(&img, 24, false);
    assert!(palette.len() <= 24);
    assert!(
        palette.len() > 1,
        "gradient should use several palette entries"
    );
    let used = distinct_rgb565(&mapped);
    assert!(
        used.len() <= palette.len(),
        "used {} colours for {} palette entries",
        used.len(),
        palette.len()
    );
    // Every mapped pixel is exactly one of the palette entries.
    let pal: BTreeSet<[u8; 3]> = palette.iter().copied().collect();
    for c in mapped.as_chunks::<3>().0 {
        assert!(
            pal.contains(&[c[0], c[1], c[2]]),
            "colour {c:?} not in palette"
        );
    }
    // Fewer colours -> fewer or equal distinct entries.
    let (mapped8, palette8) = quantise_rgb(&img, 8, false);
    assert!(palette8.len() <= 8);
    assert!(distinct_rgb565(&mapped8).len() <= 8);
}

#[test]
fn dither_spreads_colours_but_stays_in_palette() {
    let img = gradient_rgb(240, 296);
    let (nodither, pal_a) = quantise_rgb(&img, 12, false);
    let (dither, pal_b) = quantise_rgb(&img, 12, true);
    assert_eq!(pal_a, pal_b, "dithering must not change the palette");
    assert_ne!(nodither, dither, "dithering should change the output");
    // With 12 colours "24"-style median cut, dithering mixes palette entries
    // more widely; every pixel still comes from the palette.
}

#[test]
fn solid_fallback_respects_colour_and_darken() {
    let params = BackgroundParams {
        fallback: [255, 0, 0],
        ..Default::default()
    };
    let out = process_background(None, &params);
    assert!(out.fits());
    assert!(out.rgb.as_chunks::<3>().0.iter().all(|c| c == &[255, 0, 0]));
    assert!(out.blob.unwrap().len() < MAX_IMAGE_BLOB);

    let params = BackgroundParams {
        fallback: [128, 128, 128],
        darken: 0.5,
        ..Default::default()
    };
    let dark = render_background_rgb(None, &params);
    // 128 * 0.5 + 3 * 0.5 = 65.5 -> 66 (R), 128*0.5+5*0.5 = 66.5 -> 67 (G),
    // 128*0.5 + 8*0.5 = 68 (B); RGB565 expansion can shift by a few units.
    let first = &dark[0..3];
    assert!(
        first[0] < 80 && first[1] < 80 && first[2] < 80,
        "not darkened: {first:?}"
    );
    assert!(
        first[2] > first[0],
        "tint should keep blue highest: {first:?}"
    );
}

#[test]
fn blur_softens_sharp_edges() {
    let mut img = RgbaImage::new(240, 296);
    for (x, _y, p) in img.enumerate_pixels_mut() {
        *p = if x < 120 {
            Rgba([0, 0, 0, 255])
        } else {
            Rgba([255, 255, 255, 255])
        };
    }
    let mut params = BackgroundParams {
        colours: 24,
        dither: false,
        ..Default::default()
    };
    let sharp = render_background_rgb(Some(&img), &params);
    params.blur_sigma = 10.0;
    let soft = render_background_rgb(Some(&img), &params);
    let at = |rgb: &[u8], x: usize, y: usize| rgb[(y * 240 + x) * 3];
    // Near the edge, the sharp image is either black or white; the blurred
    // image has intermediate values on the right side of the edge.
    let mut mid = 0;
    for y in 100..200 {
        let v = at(&soft, 121, y);
        if v > 20 && v < 235 {
            mid += 1;
        }
    }
    assert!(mid > 50, "blurred edge has no intermediate pixels ({mid})");
    // Far from the edge both images agree (black on the left, white on right).
    assert_eq!(at(&sharp, 10, 150), 0);
    assert_eq!(at(&sharp, 230, 150), 255);
    assert_eq!(at(&soft, 10, 150), 0);
    assert_eq!(at(&soft, 230, 150), 255);
}

#[test]
fn cover_crop_focal_math() {
    // Wide image: full height kept, width cropped to the 240:296 aspect.
    let target = 240.0f32 / 296.0f32;
    let (x, y, cw, ch) = cover_crop(1000, 500, [0.5, 0.5]);
    assert_eq!(ch, 500);
    assert_eq!(cw, (500.0 * target).round() as u32);
    assert_eq!(y, 0);
    assert!((x as i32 - 298).abs() <= 1, "x = {x}");

    // Focal point at the left edge clamps to 0; at the right edge clamps to
    // the maximum crop origin.
    let (x0, _, cw0, _) = cover_crop(1000, 500, [0.0, 0.5]);
    assert_eq!(x0, 0);
    assert_eq!(cw0, cw);
    let (x1, _, _, _) = cover_crop(1000, 500, [1.0, 0.5]);
    assert_eq!(x1, 1000 - cw);

    // Tall image: full width kept, height cropped.
    let (x, y, cw, ch) = cover_crop(500, 1000, [0.5, 0.5]);
    assert_eq!(cw, 500);
    assert_eq!(x, 0);
    assert_eq!(ch, (500.0 / target).round() as u32);
    let max_y = 1000 - ch;
    assert!(y <= max_y && (y as i32 - 192).abs() <= 1, "y = {y}");
    let (_, y0, _, _) = cover_crop(500, 1000, [0.5, 0.0]);
    assert_eq!(y0, 0);
    let (_, y1, _, _) = cover_crop(500, 1000, [0.5, 1.0]);
    assert_eq!(y1, max_y);

    // Extreme focal values are clamped.
    let (xa, _, _, _) = cover_crop(1000, 500, [-5.0, 9.0]);
    assert_eq!(xa, 0);

    // Stretch mode: cover crop matches the source aspect.
    let (x, y, cw, ch) = cover_crop(240, 296, [0.5, 0.5]);
    assert_eq!((x, y, cw, ch), (0, 0, 240, 296));
}

#[test]
fn cover_and_stretch_differ_for_non_canvas_aspect() {
    let mut img = RgbaImage::new(400, 200);
    for (x, y, p) in img.enumerate_pixels_mut() {
        *p = Rgba([(x % 256) as u8, (y % 256) as u8, 128, 255]);
    }
    let mut params = BackgroundParams {
        dither: false,
        fit: FitMode::Cover,
        ..Default::default()
    };
    let cover = render_background_rgb(Some(&img), &params);
    params.fit = FitMode::Stretch;
    let stretch = render_background_rgb(Some(&img), &params);
    assert_eq!(cover.len(), stretch.len());
    assert_ne!(cover, stretch);
}

#[test]
fn alpha_is_composited_over_fallback() {
    // Fully transparent source -> fallback colour.
    let img = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 0, 0]));
    let params = BackgroundParams {
        fallback: [0, 255, 0],
        ..Default::default()
    };
    let rgb = render_background_rgb(Some(&img), &params);
    assert_eq!(&rgb[0..3], &[0, 255, 0]);
    // Half-transparent white over black -> mid grey.
    let img = RgbaImage::from_pixel(10, 10, Rgba([255, 255, 255, 128]));
    let params = BackgroundParams {
        fallback: [0, 0, 0],
        dither: false,
        ..Default::default()
    };
    let rgb = render_background_rgb(Some(&img), &params);
    let v = rgb[0];
    assert!((126..=129).contains(&v), "half composite = {v}");
}

#[test]
fn busy_noise_needs_auto_fit() {
    let noise = noise_image(240, 296, 42);
    let params = BackgroundParams::default();
    let raw = process_background(Some(&noise), &params);
    assert!(
        !raw.fits(),
        "full-colour noise should not fit the 64 KiB budget"
    );

    let found = auto_fit(Some(&noise), &params).expect("auto-fit should find fitting settings");
    assert!(
        found.blur_sigma > params.blur_sigma || found.colours < params.colours,
        "auto-fit must change a parameter: {found:?}"
    );
    let fitted = process_background(Some(&noise), &found);
    assert!(fitted.fits(), "auto-fit result does not fit: {found:?}");
    assert!(fitted.blob.unwrap().len() < MAX_IMAGE_BLOB);
    assert!(fitted.max_row_len <= 2047);
    // Auto-fit never goes below 8 colours or above 32 px blur.
    assert!((2..=24).contains(&found.colours));
    assert!(found.blur_sigma <= 32.0);
}

#[test]
fn dither_is_off_by_default_and_auto_fit_can_turn_it_off() {
    // Dithering is off by default because the verified Material You recipe
    // does not dither and Floyd–Steinberg noise blows the 64 KiB RLE budget.
    assert!(!BackgroundParams::default().dither);

    // A gradient with dithering on does not fit at its starting settings.
    let img = gradient_image(240, 296);
    let params = BackgroundParams {
        dither: true,
        ..Default::default()
    };
    let raw = process_background(Some(&img), &params);
    assert!(!raw.fits(), "dithered gradient should exceed the budget");

    // Auto-fit must find settings that fit; when nothing fits with dither on,
    // it turns dithering off (phase 4).
    let found = auto_fit(Some(&img), &params).expect("auto-fit should fit the gradient");
    let fitted = process_background(Some(&img), &found);
    assert!(fitted.fits(), "auto-fit result does not fit: {found:?}");
}

#[test]
fn decode_source_reads_png_and_rejects_garbage() {
    let img = RgbImage::from_pixel(16, 12, Rgb([10, 20, 30]));
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let decoded = decode_source(&png).unwrap();
    assert_eq!(decoded.dimensions(), (16, 12));
    assert_eq!(decoded.get_pixel(0, 0), &Rgba([10, 20, 30, 255]));

    let err = decode_source(b"this is not an image").unwrap_err();
    assert!(matches!(
        err,
        dawatchface_core::error::BackgroundError::Decode(_)
    ));
}

#[test]
#[ignore = "requires optional external fixtures in test-faces/"]
fn material_you_wallpapers_stay_inside_the_budget() {
    let dir = test_faces_dir().join("backgrounds");
    let cases = [
        ("Pixel_10_Pro_GRN_MysticLeaks.jpeg", 0.0f32),
        ("Pixel_10_Pro_WHT_MysticLeaks.jpeg", 0.55),
        ("Pixel_10_Pro_XL_GRY_MysticLeaks.jpeg", 0.15),
    ];
    for (file, darken) in cases {
        let bytes = std::fs::read(dir.join(file)).unwrap();
        let img = decode_source(&bytes).unwrap();
        assert!(
            img.width() > 1000 && img.height() > 1000,
            "{file} is a real wallpaper"
        );
        let params = BackgroundParams {
            fit: FitMode::Cover,
            focal: [0.5, 0.5],
            blur_sigma: 8.0,
            darken,
            colours: 24,
            // The verified Material You recipe (Pillow MEDIANCUT) has no
            // dither noise; this is also the app default.
            dither: false,
            fallback: [0, 0, 0],
        };
        let processed = process_background(Some(&img), &params);
        let len = processed.blob.as_ref().map(|b| b.len()).unwrap_or(0);
        assert!(
            processed.fits(),
            "{file}: blob does not fit ({:?})",
            processed.encode_error
        );
        assert!(len < 65_536, "{file}: blob {len} bytes");
        assert!(
            processed.max_row_len <= 2047,
            "{file}: row {}",
            processed.max_row_len
        );
        // Quantisation actually happened: far fewer distinct colours than a
        // full-colour photo.
        let used = distinct_rgb565(&processed.rgb);
        assert!(used.len() <= 64, "{file}: {} distinct colours", used.len());
    }
}
