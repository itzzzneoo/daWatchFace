//! Face pipeline integration tests: the default project, multi-element
//! style/table allocation, issue reporting, font fallback, fit helpers and
//! auto-fit background.

use dawatchface_core::background::process_background;
use dawatchface_core::error::IssueCode;
use dawatchface_core::face::background_params;
use dawatchface_core::face::{
    FaceInputs, auto_fit_background, compute_face, fit_to_canvas, layout_geometry,
    new_time_element, reclamp_element,
};
use dawatchface_core::layout::TIME_ELEMENT_LEN;
use dawatchface_core::pack::{ParsedElement, parse_pack, validate_old_v3};
use dawatchface_core::project::{Compatibility, Element, KIND_DIGITAL_TIME, Project, TimeLayout};
use dawatchface_core::render::compose_pack;
use dawatchface_core::store::ProjectStore;
use dawatchface_core::text::{FontStore, rasterise_digits};
use dawatchface_core::{CANVAS_H, CANVAS_W, THUMB_H, THUMB_W};
use image::{Rgba, RgbaImage};

fn has(issues: &[dawatchface_core::error::Issue], code: IssueCode) -> bool {
    issues.iter().any(|i| i.code == code)
}

fn element(name: &str, size: u32, colour: &str, x: i32, y: i32) -> Element {
    let mut el = Element::new_digital_time(name);
    el.style.size_px = size;
    el.style.colour = colour.to_string();
    el.x = x;
    el.y = y;
    el
}

fn compute(
    project: &Project,
    fonts: &FontStore,
    time: (u8, u8),
) -> dawatchface_core::face::FaceComputation {
    compute_face(&FaceInputs {
        project,
        fonts,
        background_source: None,
        preview_time: time,
    })
}

#[test]
fn default_project_with_new_time_element_builds_a_valid_pack() {
    let fonts = FontStore::new_bundled();
    let mut project = Project::new("First face");
    let el = new_time_element(&project, &fonts);

    // Default: largest size in 48..=92 (step 4) whose row box fits 224x200.
    assert_eq!(el.kind, KIND_DIGITAL_TIME);
    assert_eq!(el.name, "Time");
    assert_eq!(el.style.colour, "#FFFFFF");
    assert_eq!(el.style.font, None);
    assert!((48..=92).contains(&el.style.size_px));
    assert_eq!(el.style.size_px % 4, 0);
    let spec = el.time_spec();
    assert_eq!(spec.layout, TimeLayout::Row);
    assert_eq!(spec.digit_gap, 6);
    assert_eq!(spec.colon_gap, 22);
    let geom = dawatchface_core::face::measure_element_geometry(&project, &fonts, &el).unwrap();
    assert!(geom.fits);
    assert!(
        geom.bounds.2 <= 224 && geom.bounds.3 <= 200,
        "box {}x{}",
        geom.bounds.2,
        geom.bounds.3
    );
    // Centred on the canvas (integer division may leave a 1 px difference).
    assert!((geom.bounds.0 as u32 + geom.bounds.2 / 2).abs_diff(CANVAS_W / 2) <= 1);
    assert!((geom.bounds.1 as u32 + geom.bounds.3 / 2).abs_diff(CANVAS_H / 2) <= 1);

    project.elements.push(el.clone());
    let comp = compute(&project, &fonts, (10, 9));
    assert!(comp.issues.is_empty(), "issues: {:?}", comp.issues);
    assert!(comp.is_ready());
    let pack = comp.pack_bytes().expect("pack built");
    assert!(validate_old_v3(pack).is_empty());
    assert_eq!(pack.len() % 4, 0);

    // Stats agree with the layout.
    let layout = comp.layout.as_ref().unwrap();
    assert_eq!(comp.stats.total_bytes, layout.total);
    assert_eq!(comp.stats.element_count, 1);
    assert_eq!(comp.stats.style_tables, 1);
    assert_eq!(comp.stats.spare_tables, 3);
    assert!(comp.stats.bg_fits);
    assert_eq!(comp.stats.background_bytes, layout.bg_len);
    assert_eq!(comp.stats.preview_bytes, layout.preview_len);
    assert!(comp.stats.glyph_bytes > 0);
    assert!(comp.sha256().is_some());
    assert_eq!(comp.sha256().unwrap().len(), 64);

    // Saved pack round-trips through the parser and validator.
    let parsed = parse_pack(pack).unwrap();
    assert_eq!(parsed.tables.len(), 4);
    assert_eq!(parsed.elements.len(), 1);
    match &parsed.elements[0] {
        ParsedElement::DigitalTime(t) => {
            assert_eq!(t.tables, [0, 0, 0, 0]);
        }
        other => panic!("unexpected element {other:?}"),
    }

    // The face is pack-derived: it equals composing the pack, and differs
    // between different preview times.
    let composed = compose_pack(pack, 10, 9).unwrap();
    assert_eq!(comp.face_rgb, composed.rgb);
    assert_eq!(comp.face_rgb.len(), (CANVAS_W * CANVAS_H * 3) as usize);
    let other_time = compose_pack(pack, 23, 41).unwrap();
    assert_ne!(comp.face_rgb, other_time.rgb);

    // Overlay cells describe the same geometry as the layout.
    assert_eq!(comp.glyph_cells.len(), 1);
    let cells = &comp.glyph_cells[0];
    assert_eq!(cells.element_id, el.id);
    assert_eq!(cells.table_index, Some(0));
    assert!(cells.fits);
    let expect = layout_geometry(el.x, el.y, cells.cell_w, cells.cell_h, &spec);
    assert_eq!(cells.cells, expect.positions);
    assert_eq!(cells.bounds, expect.bounds);

    // Thumbnail is 140x163 and survives a PNG round-trip in the store.
    assert_eq!(comp.thumb_rgb.len(), (THUMB_W * THUMB_H * 3) as usize);
    let dir = tempfile::tempdir().unwrap();
    let store = ProjectStore::new(dir.path());
    let created = store.create("First face").unwrap();
    store.write_thumbnail(&created.id, &comp.thumb_rgb).unwrap();
    assert_eq!(
        store.read_thumbnail(&created.id).as_deref(),
        Some(&comp.thumb_rgb[..])
    );
}

#[test]
fn no_elements_reports_element_stream_bad() {
    let fonts = FontStore::new_bundled();
    let project = Project::new("Empty");
    let comp = compute(&project, &fonts, (10, 9));
    assert!(comp.pack.is_none());
    assert!(comp.layout.is_none());
    assert!(
        has(&comp.issues, IssueCode::ElementStreamBad),
        "{:?}",
        comp.issues
    );
    assert_eq!(comp.stats.total_bytes, 0);
    assert_eq!(comp.stats.element_count, 0);
    // Direct preview still exists so editing can continue.
    assert_eq!(comp.face_rgb.len(), (CANVAS_W * CANVAS_H * 3) as usize);
    assert!(
        comp.face_rgb
            .as_chunks::<3>()
            .0
            .iter()
            .all(|c| c == &[0, 0, 0])
    );
}

#[test]
fn four_distinct_styles_use_four_tables_and_fifth_is_reported() {
    let fonts = FontStore::new_bundled();
    let colours = ["#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00"];
    let mut project = Project::new("Styles");
    for (i, c) in colours.iter().enumerate() {
        project
            .elements
            .push(element(&format!("T{i}"), 24, c, 40, 10 + 60 * i as i32));
    }

    // Five elements with five distinct styles: the fifth has no table.
    let comp = compute(&project, &fonts, (12, 34));
    assert!(
        has(&comp.issues, IssueCode::TooManyDigitStyles),
        "{:?}",
        comp.issues
    );
    assert!(comp.pack.is_none());
    assert_eq!(comp.stats.style_tables, 4);
    let tables: Vec<Option<u8>> = comp.glyph_cells.iter().map(|c| c.table_index).collect();
    assert_eq!(tables, vec![Some(0), Some(1), Some(2), Some(3), None]);

    // Reusing one of the four styles gives a valid multi-element pack.
    project.elements[4].style.colour = "#FFFFFF".to_string();
    let comp = compute(&project, &fonts, (12, 34));
    assert!(comp.issues.is_empty(), "{:?}", comp.issues);
    let pack = comp.pack_bytes().expect("pack built");
    assert!(validate_old_v3(pack).is_empty());
    assert_eq!(comp.stats.style_tables, 4);
    assert_eq!(comp.stats.spare_tables, 0);
    assert_eq!(comp.stats.element_count, 5);
    let parsed = parse_pack(pack).unwrap();
    assert_eq!(parsed.elements.len(), 5);
    let expect_tables: Vec<[u8; 4]> = [0u8, 1, 2, 3, 0].iter().map(|&t| [t; 4]).collect();
    for (el, want) in parsed.elements.iter().zip(expect_tables) {
        match el {
            ParsedElement::DigitalTime(t) => assert_eq!(t.tables, want),
            other => panic!("unexpected element {other:?}"),
        }
    }
    // Element stream size: five 34-byte elements + >= 4 zero bytes of
    // padding, so section_off is at least 374 + 5*34 + 4 aligned to 4.
    assert!(parsed.section_off >= 374 + 5 * TIME_ELEMENT_LEN + 4);

    // Faces of the two same-style and differently-styled elements compose.
    let composed = compose_pack(pack, 12, 34).unwrap();
    assert_eq!(comp.face_rgb, composed.rgb);
}

#[test]
fn out_of_canvas_element_reports_time_does_not_fit() {
    let fonts = FontStore::new_bundled();
    let mut project = Project::new("Off canvas");
    // The box from x=230 with a 24 px-ish cell extends past 240.
    project
        .elements
        .push(element("Time", 24, "#FFFFFF", 230, 10));
    let comp = compute(&project, &fonts, (10, 9));
    assert!(
        has(&comp.issues, IssueCode::TimeDoesNotFit),
        "{:?}",
        comp.issues
    );
    assert!(comp.pack.is_none());
    assert_eq!(comp.glyph_cells.len(), 1);
    assert!(!comp.glyph_cells[0].fits);

    // Past the bottom edge as well.
    let mut project = Project::new("Off bottom");
    project
        .elements
        .push(element("Time", 24, "#FFFFFF", 10, 290));
    let comp = compute(&project, &fonts, (10, 9));
    assert!(
        has(&comp.issues, IssueCode::TimeDoesNotFit),
        "{:?}",
        comp.issues
    );
    assert!(!comp.glyph_cells[0].fits);
}

#[test]
fn missing_element_font_reports_invalid_font_and_falls_back() {
    let fonts = FontStore::new_bundled();
    let mut project = Project::new("Font fallback");
    let mut el = element("Time", 40, "#FFFFFF", 20, 40);
    el.style.font = Some("font:does-not-exist".to_string());
    project.elements.push(el);
    let comp = compute(&project, &fonts, (10, 9));
    assert!(
        has(&comp.issues, IssueCode::InvalidFont),
        "{:?}",
        comp.issues
    );
    assert!(comp.pack.is_none());
    // Falls back to bundled Google Sans Bold for the overlay geometry.
    let bold = fonts.default_face_font();
    let masks = rasterise_digits(&bold.bytes, 40).unwrap();
    assert_eq!(comp.glyph_cells[0].cell_w, masks.w);
    assert_eq!(comp.glyph_cells[0].cell_h, masks.h);

    // An unknown face font behaves the same way.
    let mut project = Project::new("Face font missing");
    project
        .elements
        .push(element("Time", 40, "#FFFFFF", 20, 40));
    project.fonts.face_font = "font:nope".to_string();
    let comp = compute(&project, &fonts, (10, 9));
    assert!(
        has(&comp.issues, IssueCode::InvalidFont),
        "{:?}",
        comp.issues
    );
    assert!(comp.glyph_cells[0].cell_w == masks.w && comp.glyph_cells[0].cell_h == masks.h);
}

#[test]
fn incompatible_project_is_read_only_and_not_exported() {
    let fonts = FontStore::new_bundled();
    let mut project = Project::new("Future");
    project.watch_face_type = "some_other_watch".to_string();
    project
        .elements
        .push(element("Time", 40, "#FFFFFF", 20, 40));
    assert!(matches!(
        project.compatibility(),
        Compatibility::ReadOnly(_)
    ));
    let comp = compute(&project, &fonts, (10, 9));
    assert!(
        has(&comp.issues, IssueCode::InvalidElement),
        "{:?}",
        comp.issues
    );
    assert!(comp.pack.is_none());

    // Unknown element kind.
    let mut project = Project::new("Unknown kind");
    project
        .elements
        .push(element("Steps", 24, "#FFFFFF", 10, 10));
    project.elements[0].kind = "steps".to_string();
    assert!(matches!(
        project.compatibility(),
        Compatibility::ReadOnly(_)
    ));
    let comp = compute(&project, &fonts, (10, 9));
    assert!(
        has(&comp.issues, IssueCode::InvalidElement),
        "{:?}",
        comp.issues
    );
    assert!(comp.pack.is_none());
}

#[test]
fn fit_to_canvas_shrinks_and_clamps_into_the_canvas() {
    let fonts = FontStore::new_bundled();
    let project = Project::new("Fit");
    let mut el = element("Time", 240, "#FFFFFF", 180, 250);
    let size = fit_to_canvas(&project, &fonts, &mut el).expect("some size fits");
    assert!((8..240).contains(&size));
    assert_eq!(el.style.size_px, size);
    let geom = dawatchface_core::face::measure_element_geometry(&project, &fonts, &el).unwrap();
    assert!(geom.fits, "geometry {geom:?}");
    assert!(geom.bounds.0 >= 0 && geom.bounds.1 >= 0);
    assert!(geom.bounds.0 + geom.bounds.2 as i32 <= CANVAS_W as i32);
    assert!(geom.bounds.1 + geom.bounds.3 as i32 <= CANVAS_H as i32);
    // The chosen size is the largest <= 240 that fits with these gaps:
    // one px larger must not fit horizontally or vertically.
    let mut larger = el.clone();
    larger.style.size_px = size + 1;
    let g2 = dawatchface_core::face::measure_element_geometry(&project, &fonts, &larger).unwrap();
    assert!(
        g2.bounds.2 > CANVAS_W || g2.bounds.3 > CANVAS_H,
        "size {} would also fit: {g2:?}",
        size + 1
    );
}

#[test]
fn reclamp_reduces_size_only_when_the_arrangement_overflows() {
    let fonts = FontStore::new_bundled();
    let project = Project::new("Reclamp");

    // The default row element fits, so reclamping changes nothing.
    let mut row = new_time_element(&project, &fonts);
    let size = row.style.size_px;
    let (x0, y0) = (row.x, row.y);
    let changed = reclamp_element(&project, &fonts, &mut row).unwrap();
    assert_eq!(changed, None, "a fitting row must not be resized");
    assert_eq!(row.style.size_px, size);
    assert_eq!((row.x, row.y), (x0, y0));

    // Clamp position only, keeping the size.
    let mut moved = row.clone();
    moved.x = 235;
    moved.y = 290;
    let changed = reclamp_element(&project, &fonts, &mut moved).unwrap();
    assert_eq!(changed, None);
    assert_eq!(moved.style.size_px, size);
    let g = dawatchface_core::face::measure_element_geometry(&project, &fonts, &moved).unwrap();
    assert!(g.fits, "position was not clamped: {g:?}");

    // Stacked layout at 200 px is taller than the 296 px canvas, so it must
    // shrink until it fits; the layout choice itself is kept.
    let mut stacked = element("Time", 200, "#FFFFFF", 0, 0);
    stacked.time.as_mut().unwrap().layout = TimeLayout::Stacked;
    let before =
        dawatchface_core::face::measure_element_geometry(&project, &fonts, &stacked).unwrap();
    assert!(
        !before.fits,
        "fixture should overflow before reclamping: {before:?}"
    );
    let changed = reclamp_element(&project, &fonts, &mut stacked).unwrap();
    let new_size = changed.expect("stacked layout should reduce the size");
    assert!(new_size < 200);
    assert_eq!(stacked.style.size_px, new_size);
    let g = dawatchface_core::face::measure_element_geometry(&project, &fonts, &stacked).unwrap();
    assert!(g.fits, "stacked geometry still overflows: {g:?}");
    assert_eq!(stacked.time.as_ref().unwrap().layout, TimeLayout::Stacked);
}

#[test]
fn missing_background_asset_is_reported_but_flat_fallback_renders() {
    let fonts = FontStore::new_bundled();
    let mut project = Project::new("Missing bg");
    project.background.image = Some("assets/background.png".to_string());
    project
        .elements
        .push(element("Time", 40, "#FFFFFF", 20, 40));
    let comp = compute(&project, &fonts, (10, 9));
    assert!(
        has(&comp.issues, IssueCode::MissingBackground),
        "{:?}",
        comp.issues
    );
    assert!(comp.pack.is_none());
    assert!(comp.stats.bg_fits, "fallback colour fits");
    // The fallback colour (black) is used.
    assert_eq!(
        comp.bg_preview_rgb.len(),
        (CANVAS_W * CANVAS_H * 3) as usize
    );
}

#[test]
fn auto_fit_background_updates_project_and_fits() {
    // Gradient with dither on: does not fit initially.
    let mut img = RgbaImage::new(CANVAS_W, CANVAS_H);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let r = (x * 255 / CANVAS_W) as u8;
        let g = (y * 255 / CANVAS_H) as u8;
        let b = ((x + y) % 256) as u8;
        *p = Rgba([r, g, b, 255]);
    }
    let mut project = Project::new("Auto fit");
    project.background.dither = true;
    let before = process_background(Some(&img), &background_params(&project));
    assert!(!before.fits(), "dithered gradient should not fit");

    assert!(auto_fit_background(&mut project, Some(&img)));
    let after = process_background(Some(&img), &background_params(&project));
    assert!(
        after.fits(),
        "auto-fit settings must fit: {:?}",
        project.background
    );
    assert!(after.blob.as_ref().unwrap().len() < 65_536);
    assert!(after.max_row_len <= 2047);
    // Phase 4 turns dithering off when nothing else fit (or an earlier phase
    // changed blur/colours).
    assert!(
        !project.background.dither
            || project.background.blur_sigma > 0.0
            || project.background.colours < 24
    );
}
