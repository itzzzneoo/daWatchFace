//! `dawatchface-cli` - headless oracle for the daWatchFace core.
//!
//! Commands:
//!   inspect <pack.bin> [--json]
//!   validate <pack.bin> [--json]
//!   render <pack.bin> -o face.png [--thumb thumb.png] [--time HH:MM]
//!   build-black-time -o out.bin
//!   decode-bg <image> -o bg.png [--blur N] [--darken F] [--colours N] [--dither]
//!               [--no-dither] [--stretch] [--auto-fit] [--focal X,Y]
//!   face <project-id> [--data-dir DIR] [--time HH:MM] [-o face.png]
//!        [--bin out.bin] [--thumb thumb.png]
//!   corpus <dir>
//!   ble info | scan | upload

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow, bail};
use dawatchface_core::background::{
    BackgroundParams, FitMode, auto_fit, decode_source, process_background,
};
use dawatchface_core::error::Issue;
use dawatchface_core::fsutil::write_atomic;
use dawatchface_core::layout::{Bitmap, FaceInput, GlyphSet, TimeElementDef};
use dawatchface_core::pack::{ParsedElement, parse_pack, validate_old_v3};
use dawatchface_core::pixel::{Pixel, Rgb565};
use dawatchface_core::project::parse_preview_time;
use dawatchface_core::render::{ComposedFace, compose_pack, downscale_thumb, encode_png_rgb};
use dawatchface_core::store::ProjectStore;
use dawatchface_core::tinyfont::tiny_digit_set;
use dawatchface_core::{CANVAS_H, CANVAS_W, NUM_TABLES, THUMB_H, THUMB_W};

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!(
        "daWatchFace CLI {}\n\n\
         USAGE:\n  dawatchface-cli <command> [options]\n\n\
         COMMANDS:\n\
         \x20 inspect <pack.bin> [--json]                 Parse and summarise a pack\n\
         \x20 validate <pack.bin> [--json]                Run the strict old-v3 validator (exit 1 if invalid)\n\
         \x20 render <pack.bin> -o face.png [--thumb t.png] [--time HH:MM]\n\
         \x20 build-black-time -o out.bin                 Build the golden black_time fixture\n\
         \x20 decode-bg <image> -o bg.png [--blur N] [--darken F] [--colours N] [--dither|--no-dither]\n\
         \x20              [--stretch] [--focal X,Y] [--auto-fit]\n\
         \x20 face <project-id> [--data-dir DIR] [--time HH:MM] [-o face.png] [--bin out.bin] [--thumb t.png]\n\
         \x20 corpus <dir>                               Parse/validate every .bin under a folder\n\
         \x20 ble info | scan | upload                    Bluetooth upload status",
        env!("CARGO_PKG_VERSION")
    );
}

fn run(args: &[String]) -> Result<ExitCode> {
    match args[0].as_str() {
        "inspect" => cmd_inspect(&args[1..]),
        "validate" => cmd_validate(&args[1..]),
        "render" => cmd_render(&args[1..]),
        "build-black-time" => cmd_build_black_time(&args[1..]),
        "decode-bg" => cmd_decode_bg(&args[1..]),
        "face" => cmd_face(&args[1..]),
        "corpus" => cmd_corpus(&args[1..]),
        "ble" => cmd_ble(&args[1..]),
        other => Err(anyhow!("unknown command '{other}' (try --help)")),
    }
}

/// Options after the positional arguments: flags and `--key value` pairs.
struct Opts {
    positional: Vec<String>,
    flags: Vec<String>,
    values: Vec<(String, String)>,
}

impl Opts {
    fn parse(args: &[String], flags: &[&str]) -> Result<Self> {
        let mut positional = Vec::new();
        let mut flag_set = Vec::new();
        let mut values = Vec::new();
        let mut i = 0;
        while i < args.len() {
            let a = &args[i];
            if flags.contains(&a.as_str()) {
                flag_set.push(a.clone());
                i += 1;
            } else if let Some((k, v)) = a.split_once('=').filter(|(k, _)| k.starts_with("--")) {
                values.push((k.to_string(), v.to_string()));
                i += 1;
            } else if a.starts_with("--") || (a.starts_with('-') && a.len() == 2) {
                let v = args
                    .get(i + 1)
                    .ok_or_else(|| anyhow!("option {a} needs a value"))?;
                values.push((a.clone(), v.clone()));
                i += 2;
            } else {
                positional.push(a.clone());
                i += 1;
            }
        }
        Ok(Self {
            positional,
            flags: flag_set,
            values,
        })
    }

    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }

    fn value(&self, names: &[&str]) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(k, _)| names.contains(&k.as_str()))
            .map(|(_, v)| v.as_str())
    }

    fn required(&self, names: &[&str], what: &str) -> Result<String> {
        self.value(names)
            .map(str::to_string)
            .ok_or_else(|| anyhow!("missing {what} (one of {})", names.join(", ")))
    }

    fn single_positional(&self, what: &str) -> Result<&str> {
        match self.positional.as_slice() {
            [one] => Ok(one.as_str()),
            [] => Err(anyhow!("missing {what}")),
            _ => Err(anyhow!(
                "unexpected extra argument '{}'",
                self.positional[1]
            )),
        }
    }
}

fn read_file(path: &str) -> Result<Vec<u8>> {
    std::fs::read(path).with_context(|| format!("could not read {path}"))
}

fn write_file(path: &str, bytes: &[u8]) -> Result<()> {
    let p = Path::new(path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("could not create {}", parent.display()))?;
        }
    }
    write_atomic(p, bytes).with_context(|| format!("could not write {path}"))
}

fn parse_time_opt(opts: &Opts) -> Result<(u8, u8)> {
    match opts.value(&["--time", "-t"]) {
        Some(s) => parse_preview_time(s)
            .ok_or_else(|| anyhow!("invalid --time '{s}' (expected HH:MM, 24-hour)")),
        None => Ok((10, 9)),
    }
}

// ---------------------------------------------------------------------------
// inspect / validate
// ---------------------------------------------------------------------------

fn cmd_inspect(args: &[String]) -> Result<ExitCode> {
    let opts = Opts::parse(args, &["--json"])?;
    let path = opts.single_positional("pack path")?;
    let bytes = read_file(path)?;
    let sha = dawatchface_core::fsutil::sha256_hex(&bytes);
    let issues = validate_old_v3(&bytes);
    let parsed = match parse_pack(&bytes) {
        Ok(p) => p,
        Err(e) => {
            if opts.flag("--json") {
                println!(
                    "{}",
                    serde_json::json!({
                        "path": path, "size": bytes.len(), "sha256": sha,
                        "parse_error": e.to_string(), "issues": issue_json(&issues),
                    })
                );
            } else {
                println!("{path}: {} bytes sha256 {sha}", bytes.len());
                println!("  parse error: {e}");
                print_issues(&issues);
            }
            return Ok(ExitCode::from(1));
        }
    };

    if opts.flag("--json") {
        let tables: Vec<_> = parsed
            .tables
            .iter()
            .map(|t| {
                let g = &t.glyphs;
                let dims = g.first().map(|r| (r.w, r.h));
                serde_json::json!({
                    "index": t.index,
                    "dims": dims,
                    "uniform": g.iter().all(|r| Some((r.w, r.h)) == dims),
                    "glyphs": g.iter().map(|r| serde_json::json!({
                        "offset": r.offset, "w": r.w, "h": r.h
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let elements: Vec<_> = parsed
            .elements
            .iter()
            .map(|el| match el {
                ParsedElement::DigitalTime(t) => serde_json::json!({
                    "tag": 2, "kind": "digital_time", "tables": t.tables,
                    "positions": t.positions, "reserved_zero": t.reserved.iter().all(|&b| b == 0),
                }),
                ParsedElement::Other { tag, raw } => serde_json::json!({
                    "tag": tag, "kind": "other", "raw_len": raw.len(),
                }),
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "path": path, "size": bytes.len(), "sha256": sha,
                "header": {
                    "preview_off": parsed.preview_off,
                    "thumb_w": parsed.thumb_w, "thumb_h": parsed.thumb_h,
                    "first_table_off": parsed.first_table_off,
                    "container_off": parsed.container_off,
                },
                "tables": tables,
                "tables_end": parsed.tables_end,
                "container": {
                    "section_off": parsed.section_off, "bg_off": parsed.bg_off,
                    "canvas_w": parsed.canvas_w, "canvas_h": parsed.canvas_h,
                },
                "elements": elements,
                "elements_end": parsed.elements_end,
                "background": { "bytes": parsed.background_blob_len(), "width": parsed.background.width, "height": parsed.background.height },
                "preview": { "bytes": parsed.preview_blob_len(), "width": parsed.preview.width, "height": parsed.preview.height },
                "issues": issue_json(&issues),
            })
        );
        return Ok(ExitCode::SUCCESS);
    }

    println!("{path}");
    println!(
        "  size          {} bytes ({} mod 4)",
        bytes.len(),
        bytes.len() % 4
    );
    println!("  sha256        {sha}");
    println!(
        "  header        preview_off={} thumb={}x{} first_table_off={} container_off={}",
        parsed.preview_off,
        parsed.thumb_w,
        parsed.thumb_h,
        parsed.first_table_off,
        parsed.container_off
    );
    println!(
        "  tables        {} (end at {})",
        parsed.tables.len(),
        parsed.tables_end
    );
    for t in &parsed.tables {
        let mut dims: Vec<(u16, u16)> = t.glyphs.iter().map(|g| (g.w, g.h)).collect();
        dims.sort();
        dims.dedup();
        let dim_str: Vec<String> = dims.iter().map(|(w, h)| format!("{w}x{h}")).collect();
        println!(
            "    table {}     index={} glyphs={} dims={} first_off={}",
            t.index,
            t.index,
            t.glyphs.len(),
            dim_str.join("/"),
            t.glyphs.first().map(|g| g.offset).unwrap_or(0)
        );
    }
    println!(
        "  container     canvas={}x{} section_off={} bg_off={}",
        parsed.canvas_w, parsed.canvas_h, parsed.section_off, parsed.bg_off
    );
    println!(
        "  elements      {} (stream ends at {})",
        parsed.elements.len(),
        parsed.elements_end
    );
    for (i, el) in parsed.elements.iter().enumerate() {
        match el {
            ParsedElement::DigitalTime(t) => println!(
                "    [{i}] 0x02 digital_time tables={:?} positions={:?} reserved_zero={}",
                t.tables,
                t.positions,
                t.reserved.iter().all(|&b| b == 0)
            ),
            ParsedElement::Other { tag, raw } => {
                println!(
                    "    [{i}] 0x{tag:02X} (not encodable in v1.0) raw_len={}",
                    raw.len()
                )
            }
        }
    }
    println!(
        "  background    {} bytes, {}x{}, opaque={}",
        parsed.background_blob_len(),
        parsed.background.width,
        parsed.background.height,
        parsed.background.pixels.iter().all(|p| p.a == 0xFF)
    );
    println!(
        "  preview       {} bytes at {}, {}x{}",
        parsed.preview_blob_len(),
        parsed.preview_off,
        parsed.preview.width,
        parsed.preview.height
    );
    if issues.is_empty() {
        println!("  validation    OK (old-v3)");
    } else {
        print_issues(&issues);
    }
    Ok(ExitCode::SUCCESS)
}

fn issue_json(issues: &[Issue]) -> Vec<serde_json::Value> {
    issues
        .iter()
        .map(|i| {
            serde_json::json!({
                "code": i.code.as_str(), "message": i.message, "hint": i.hint,
            })
        })
        .collect()
}

fn print_issues(issues: &[Issue]) {
    if issues.is_empty() {
        println!("  validation    OK");
        return;
    }
    println!("  validation    {} issue(s):", issues.len());
    for i in issues {
        println!("    [{}] {}", i.code.as_str(), i.message);
        if let Some(h) = &i.hint {
            println!("        hint: {h}");
        }
    }
}

fn cmd_validate(args: &[String]) -> Result<ExitCode> {
    let opts = Opts::parse(args, &["--json", "--old-v3"])?;
    let path = opts.single_positional("pack path")?;
    let bytes = read_file(path)?;
    let issues = validate_old_v3(&bytes);
    if opts.flag("--json") {
        println!(
            "{}",
            serde_json::json!({
                "path": path, "size": bytes.len(), "valid": issues.is_empty(),
                "issues": issue_json(&issues),
            })
        );
    } else if issues.is_empty() {
        println!("{}: valid old-v3 pack ({} bytes)", path, bytes.len());
    } else {
        println!("{}: INVALID ({} issue(s))", path, issues.len());
        print_issues(&issues);
    }
    Ok(if issues.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

// ---------------------------------------------------------------------------
// render
// ---------------------------------------------------------------------------

fn cmd_render(args: &[String]) -> Result<ExitCode> {
    let opts = Opts::parse(args, &[])?;
    let path = opts.single_positional("pack path")?;
    let out = opts.required(&["-o", "--out"], "output path (-o face.png)")?;
    let bytes = read_file(path)?;
    let issues = validate_old_v3(&bytes);
    if !issues.is_empty() {
        eprintln!("{path}: refusing to render an invalid pack");
        print_issues(&issues);
        return Ok(ExitCode::from(1));
    }
    let (hh, mm) = parse_time_opt(&opts)?;
    let face: ComposedFace =
        compose_pack(&bytes, hh, mm).with_context(|| format!("could not compose {path}"))?;
    let png = encode_png_rgb(&face.rgb, face.w, face.h)
        .map_err(|e| anyhow!("could not encode face PNG: {e}"))?;
    write_file(&out, &png)?;
    println!("wrote {out} ({}x{}, {} bytes)", face.w, face.h, png.len());

    if let Some(thumb_out) = opts.value(&["--thumb"]) {
        let thumb_rgb = downscale_thumb(&face.rgb);
        let thumb_png = encode_png_rgb(&thumb_rgb, THUMB_W, THUMB_H)
            .map_err(|e| anyhow!("could not encode thumbnail PNG: {e}"))?;
        write_file(thumb_out, &thumb_png)?;
        println!(
            "wrote {thumb_out} ({THUMB_W}x{THUMB_H}, {} bytes)",
            thumb_png.len()
        );
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------
// build-black-time (golden fixture)
// ---------------------------------------------------------------------------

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
        _ => "",
    }
}

/// Seven-segment digit bitmap matching the reference black-clock encoder.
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
    Bitmap::new(w, h, pixels).expect("digit bitmap")
}

fn solid(w: u16, h: u16, px: Pixel) -> Bitmap {
    Bitmap::new(w, h, vec![px; w as usize * h as usize]).expect("solid bitmap")
}

fn black_time_fixture() -> FaceInput {
    const DW: u16 = 48;
    const DH: u16 = 76;
    const DT: i32 = 7;
    const G_SMALL: i32 = 6;
    const G_COLON: i32 = 20;

    let total_w = 4 * DW as i32 + 2 * G_SMALL + G_COLON;
    let x0 = (CANVAS_W as i32 - total_w) / 2;
    let y0 = (CANVAS_H as i32 - DH as i32) / 2;
    let xs = [
        x0,
        x0 + DW as i32 + G_SMALL,
        x0 + DW as i32 + G_SMALL + DW as i32 + G_COLON,
        x0 + DW as i32 + G_SMALL + DW as i32 + G_COLON + DW as i32 + G_SMALL,
    ];

    let background = solid(CANVAS_W as u16, CANVAS_H as u16, Pixel::OPAQUE_BLACK);
    let big: Vec<Bitmap> = (0..10u8).map(|d| digit_bitmap(d, DW, DH, DT)).collect();
    let tiny: Vec<Bitmap> = tiny_digit_set()
        .into_iter()
        .map(|px| Bitmap::new(8, 12, px).expect("tiny bitmap"))
        .collect();
    let mut tables = vec![GlyphSet::new(big).expect("big glyph set")];
    for _ in 1..NUM_TABLES {
        tables.push(GlyphSet::new(tiny.clone()).expect("tiny glyph set"));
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
    let preview = Bitmap::new(THUMB_W as u16, THUMB_H as u16, prev).expect("preview bitmap");

    FaceInput {
        background,
        tables,
        elements: vec![TimeElementDef {
            tables: [0; 4],
            positions: std::array::from_fn(|k| (xs[k] as u16, y0 as u16)),
        }],
        preview,
    }
}

fn cmd_build_black_time(args: &[String]) -> Result<ExitCode> {
    let opts = Opts::parse(args, &[])?;
    let out = opts.required(&["-o", "--out"], "output path (-o out.bin)")?;
    let build = black_time_fixture()
        .build()
        .map_err(|e| anyhow!("could not build black_time: {e}"))?;
    let issues = validate_old_v3(&build.bytes);
    if !issues.is_empty() {
        print_issues(&issues);
        bail!("built fixture failed validation");
    }
    write_file(&out, &build.bytes)?;
    let sha = dawatchface_core::fsutil::sha256_hex(&build.bytes);
    println!(
        "wrote {out}: {} bytes, sha256 {sha}{}",
        build.bytes.len(),
        if sha == "d8b73798d5d3d02be39a0c17f9a6409aea71b6187b8543995da003a1596f144d" {
            " (matches golden black_time.bin)"
        } else {
            ""
        }
    );
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------
// decode-bg
// ---------------------------------------------------------------------------

fn cmd_decode_bg(args: &[String]) -> Result<ExitCode> {
    let opts = Opts::parse(
        args,
        &["--dither", "--no-dither", "--stretch", "--auto-fit"],
    )?;
    let src_path = opts.single_positional("source image")?;
    let out = opts.required(&["-o", "--out"], "output path (-o bg.png)")?;

    let bytes = read_file(src_path)?;
    let img = decode_source(&bytes).map_err(|e| anyhow!("{src_path}: {e}"))?;

    let mut params = BackgroundParams::default();
    if let Some(v) = opts.value(&["--blur"]) {
        params.blur_sigma = v.parse::<f32>().context("--blur expects a number")?;
    }
    if let Some(v) = opts.value(&["--darken"]) {
        params.darken = v.parse::<f32>().context("--darken expects a number")?;
    }
    if let Some(v) = opts.value(&["--colours", "--colors"]) {
        params.colours = v.parse::<u8>().context("--colours expects 2-64")?;
    }
    if opts.flag("--dither") {
        params.dither = true;
    }
    if opts.flag("--no-dither") {
        params.dither = false;
    }
    if opts.flag("--stretch") {
        params.fit = FitMode::Stretch;
    }
    if let Some(v) = opts.value(&["--focal"]) {
        let (x, y) = v
            .split_once(',')
            .ok_or_else(|| anyhow!("--focal expects X,Y"))?;
        params.focal = [
            x.trim().parse::<f32>().context("--focal X")?,
            y.trim().parse::<f32>().context("--focal Y")?,
        ];
    }
    params.blur_sigma = params.blur_sigma.clamp(0.0, 32.0);
    params.darken = params.darken.clamp(0.0, 0.9);
    params.colours = params.colours.clamp(2, 64);
    params.focal = [
        params.focal[0].clamp(0.0, 1.0),
        params.focal[1].clamp(0.0, 1.0),
    ];

    let mut result = process_background(Some(&img), &params);
    if !result.fits() && opts.flag("--auto-fit") {
        if let Some(found) = auto_fit(Some(&img), &params) {
            println!(
                "auto-fit: blur {} px, colours {}, dither {}",
                found.blur_sigma, found.colours, found.dither
            );
            params = found;
            result = process_background(Some(&img), &params);
        }
    }

    let png = encode_png_rgb(&result.rgb, CANVAS_W, CANVAS_H)
        .map_err(|e| anyhow!("could not encode background PNG: {e}"))?;
    write_file(&out, &png)?;
    println!(
        "source {}x{} -> wrote {out} ({} bytes PNG)",
        img.width(),
        img.height(),
        png.len()
    );
    println!(
        "params: blur {} px, darken {:.2}, colours {}, dither {}, fit {:?}, focal {:.2},{:.2}",
        params.blur_sigma,
        params.darken,
        params.colours,
        params.dither,
        params.fit,
        params.focal[0],
        params.focal[1]
    );
    match &result.blob {
        Some(blob) => println!(
            "background blob: {} bytes / 65536 limit, max row RLE {} / 2047, fits",
            blob.len(),
            result.max_row_len
        ),
        None => {
            println!(
                "background blob: DOES NOT FIT ({})",
                result
                    .encode_error
                    .as_ref()
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "over budget".to_string())
            );
            return Ok(ExitCode::from(1));
        }
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------
// face (project pipeline)
// ---------------------------------------------------------------------------

fn cmd_face(args: &[String]) -> Result<ExitCode> {
    let opts = Opts::parse(args, &[])?;
    let id = opts.single_positional("project id")?.to_string();
    let store = match opts.value(&["--data-dir"]) {
        Some(dir) => ProjectStore::new(dir),
        None => ProjectStore::open_default().context("could not open the default data folder")?,
    };
    let loaded = store.load(&id).map_err(|e| anyhow!("{e}"))?;
    let project = loaded.project;
    for n in &loaded.notices {
        eprintln!("notice: {n}");
    }
    let (hh, mm) = parse_time_opt(&opts)?;
    let comp = store.compute(&project, (hh, mm));
    println!(
        "project '{}' ({}) at {:02}:{:02}",
        project.name, project.id, hh, mm
    );
    println!(
        "background: blob {:?} bytes, fits={}; style tables: {}, spare: {}, elements: {}",
        comp.stats.bg_blob_len,
        comp.stats.bg_fits,
        comp.stats.style_tables,
        comp.stats.spare_tables,
        comp.stats.element_count
    );
    if comp.issues.is_empty() {
        println!(
            "pack: {} bytes (bg {}, preview {}, glyphs {}), sha256 {}",
            comp.stats.total_bytes,
            comp.stats.background_bytes,
            comp.stats.preview_bytes,
            comp.stats.glyph_bytes,
            comp.sha256().unwrap_or("-")
        );
    } else {
        println!("issues ({}):", comp.issues.len());
        for i in &comp.issues {
            println!("  [{}] {}", i.code.as_str(), i.message);
            if let Some(h) = &i.hint {
                println!("      hint: {h}");
            }
        }
    }

    if let Some(out) = opts.value(&["-o", "--out", "--render"]) {
        let png = encode_png_rgb(&comp.face_rgb, CANVAS_W, CANVAS_H)
            .map_err(|e| anyhow!("could not encode face PNG: {e}"))?;
        write_file(out, &png)?;
        println!("wrote {out}");
    }
    if let Some(out) = opts.value(&["--thumb"]) {
        let png = encode_png_rgb(&comp.thumb_rgb, THUMB_W, THUMB_H)
            .map_err(|e| anyhow!("could not encode thumbnail PNG: {e}"))?;
        write_file(out, &png)?;
        println!("wrote {out}");
    }
    if let Some(out) = opts.value(&["--bin", "--export"]) {
        match comp.pack_bytes() {
            Some(pack) => {
                write_file(out, pack)?;
                println!("wrote {out} ({} bytes)", pack.len());
            }
            None => {
                bail!("cannot export: the face has issues");
            }
        }
    }
    if !comp.issues.is_empty() {
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------
// corpus
// ---------------------------------------------------------------------------

fn collect_bins(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_bins(&p, out);
        } else if p
            .extension()
            .map(|e| e.eq_ignore_ascii_case("bin"))
            .unwrap_or(false)
        {
            out.push(p);
        }
    }
}

fn cmd_corpus(args: &[String]) -> Result<ExitCode> {
    let opts = Opts::parse(args, &[])?;
    let dir = opts.single_positional("corpus directory")?;
    let mut files = Vec::new();
    collect_bins(Path::new(dir), &mut files);
    files.sort();
    if files.is_empty() {
        bail!("no .bin files found under {dir}");
    }
    let mut parse_ok = 0usize;
    let mut valid = 0usize;
    for f in &files {
        let name = f.strip_prefix(dir).unwrap_or(f).display().to_string();
        let bytes = std::fs::read(f)?;
        match parse_pack(&bytes) {
            Ok(p) => {
                parse_ok += 1;
                let issues = validate_old_v3(&bytes);
                if issues.is_empty() {
                    valid += 1;
                }
                let kinds: Vec<String> = p
                    .elements
                    .iter()
                    .map(|e| format!("0x{:02X}", e.tag()))
                    .collect();
                let mut codes: Vec<&str> = issues.iter().map(|i| i.code.as_str()).collect();
                codes.sort();
                codes.dedup();
                println!(
                    "{name}: {} B, tables {}, elements {} [{}], preview {}, old-v3 {}",
                    bytes.len(),
                    p.tables.len(),
                    p.elements.len(),
                    kinds.join(","),
                    p.preview_off,
                    if codes.is_empty() {
                        "CLEAN".to_string()
                    } else {
                        codes.join(",")
                    }
                );
            }
            Err(e) => println!("{name}: {} B, parse error: {e}", bytes.len()),
        }
    }
    println!(
        "{} file(s): {} parse OK, {} valid old-v3, {} rejected by the old-v3 gate",
        files.len(),
        parse_ok,
        valid,
        files.len() - valid
    );
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------
// ble
// ---------------------------------------------------------------------------

fn cmd_ble(args: &[String]) -> Result<ExitCode> {
    let sub = args.first().map(String::as_str).unwrap_or("info");
    match sub {
        "info" => {
            println!(
                "Bluetooth upload supported: {}",
                dawatchface_ble::upload_supported()
            );
            println!("{}", dawatchface_ble::transport_status());
            Ok(ExitCode::SUCCESS)
        }
        "scan" | "upload" => {
            eprintln!("{}", dawatchface_ble::transport_status());
            eprintln!("Use Export to save a .bin and install it with the phone app instead.");
            Ok(ExitCode::from(1))
        }
        other => Err(anyhow!(
            "unknown ble subcommand '{other}' (info|scan|upload)"
        )),
    }
}
