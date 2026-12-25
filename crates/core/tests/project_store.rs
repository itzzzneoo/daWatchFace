//! Project model + storage tests: tolerant JSON loading, unknown-field
//! preservation, normalisation, read-only handling, the store CRUD surface,
//! asset imports, thumbnails and settings.

use std::fs;
use std::path::{Path, PathBuf};

use dawatchface_core::error::{IssueCode, StoreError};
use dawatchface_core::face::{FaceInputs, compute_face, new_time_element};
use dawatchface_core::fsutil::sha256_hex;
use dawatchface_core::project::{
    BackgroundSettings, Compatibility, Element, KIND_DIGITAL_TIME, Project, SCHEMA_VERSION,
    WATCH_FACE_TYPE, parse_preview_time,
};
use dawatchface_core::store::{AppSettings, ProjectStore};
use dawatchface_core::text::{BUILTIN_BOLD, BUILTIN_MEDIUM, FontStore};
use dawatchface_core::{CANVAS_H, CANVAS_W, THUMB_H, THUMB_W};

fn tmp_store() -> (tempfile::TempDir, ProjectStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = ProjectStore::new(dir.path());
    fs::create_dir_all(store.projects_dir()).unwrap();
    (dir, store)
}

fn assets_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn write_png(path: &Path, w: u32, h: u32) {
    let mut img = image::RgbImage::new(w, h);
    for (x, y, p) in img.enumerate_pixels_mut() {
        *p = image::Rgb([(x * 7 % 256) as u8, (y * 5 % 256) as u8, 128]);
    }
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    fs::write(path, bytes).unwrap();
}

// ---------------------------------------------------------------------------
// JSON model
// ---------------------------------------------------------------------------

#[test]
fn project_defaults_match_the_spec() {
    let p = Project::new("  My face  ");
    assert_eq!(p.name, "My face");
    assert_eq!(p.schema_version, SCHEMA_VERSION);
    assert_eq!(p.watch_face_type, WATCH_FACE_TYPE);
    assert_eq!((p.canvas.width, p.canvas.height), (CANVAS_W, CANVAS_H));
    assert_eq!(p.preview_time, "10:09");
    assert_eq!(p.preview_time_hm(), (10, 9));
    assert!(p.id.len() >= 32);
    assert!(!p.created_at.is_empty() && p.created_at == p.updated_at);

    let bg = &p.background;
    assert_eq!(bg.image, None);
    assert_eq!(bg.fit, dawatchface_core::background::FitMode::Cover);
    assert_eq!((bg.focal.x, bg.focal.y), (0.5, 0.5));
    assert_eq!(bg.blur_sigma, 0.0);
    assert_eq!(bg.darken, 0.0);
    assert_eq!(bg.colours, 24);
    assert!(!bg.dither, "dither is off by default");
    assert_eq!(bg.fallback_colour, "#000000");
    assert_eq!(*bg, BackgroundSettings::default());

    assert_eq!(p.fonts.face_font, BUILTIN_BOLD);
    assert!(p.fonts.custom.is_empty());
    assert!(p.elements.is_empty());

    // Empty names fall back to the default project name.
    assert_eq!(Project::new("   ").name, "Untitled face");

    // Preview time helpers.
    assert_eq!(parse_preview_time("10:09"), Some((10, 9)));
    assert_eq!(parse_preview_time("0:00"), Some((0, 0)));
    assert_eq!(parse_preview_time("23:59"), Some((23, 59)));
    assert_eq!(parse_preview_time("24:00"), None);
    assert_eq!(parse_preview_time("10:60"), None);
    assert_eq!(parse_preview_time("1:2"), None);
    assert_eq!(parse_preview_time("nope"), None);
}

#[test]
fn json_round_trip_and_unknown_fields_are_preserved() {
    let (_dir, store) = tmp_store();
    let mut project = store.create("Round trip").unwrap();
    let fonts = FontStore::new_bundled();
    project.elements.push(new_time_element(&project, &fonts));
    project.background.blur_sigma = 4.0;
    project.background.colours = 16;
    project.background.focal.x = 0.25;
    project.fonts.face_font = BUILTIN_MEDIUM.to_string();
    store.save(&mut project).unwrap();

    let loaded = store.load(&project.id).unwrap();
    assert!(loaded.notices.is_empty(), "notices: {:?}", loaded.notices);
    assert_eq!(loaded.project, project);
    assert_eq!(loaded.project.elements.len(), 1);
    assert_eq!(loaded.project.elements[0].kind, KIND_DIGITAL_TIME);

    // Pretty JSON has a trailing newline and stable formatting.
    let raw = store.load_raw_json(&project.id).unwrap();
    assert!(raw.ends_with("}\n"));
    assert!(raw.contains("\n  \"schema_version\": 1,"));
    // Saving the same content again produces the same field order.
    let again = loaded.project.to_json_pretty().unwrap();
    assert_eq!(raw, again);

    // Unknown fields at every level survive load -> save.
    let id = project.id.clone();
    let json_path = store.project_dir(&id).join("project.json");
    let mut value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let obj = value.as_object_mut().unwrap();
    obj.insert("future_top".into(), serde_json::json!({"a": 1}));
    obj["background"]
        .as_object_mut()
        .unwrap()
        .insert("future_bg".into(), serde_json::json!("keep"));
    obj["background"]["focal"]
        .as_object_mut()
        .unwrap()
        .insert("future_focal".into(), serde_json::json!(true));
    obj["fonts"]
        .as_object_mut()
        .unwrap()
        .insert("future_fonts".into(), serde_json::json!([1, 2, 3]));
    obj["canvas"]
        .as_object_mut()
        .unwrap()
        .insert("future_canvas".into(), serde_json::json!(null));
    obj["elements"][0]
        .as_object_mut()
        .unwrap()
        .insert("future_el".into(), serde_json::json!("x"));
    obj["elements"][0]["style"]
        .as_object_mut()
        .unwrap()
        .insert("future_style".into(), serde_json::json!(5));
    obj["elements"][0]["time"]
        .as_object_mut()
        .unwrap()
        .insert("future_time".into(), serde_json::json!(6));
    fs::write(&json_path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

    let mut loaded = store.load(&id).unwrap().project;
    assert!(loaded.extra.contains_key("future_top"));
    assert!(loaded.background.extra.contains_key("future_bg"));
    assert!(loaded.background.focal.extra.contains_key("future_focal"));
    assert!(loaded.fonts.extra.contains_key("future_fonts"));
    assert!(loaded.canvas.extra.contains_key("future_canvas"));
    assert!(loaded.elements[0].extra.contains_key("future_el"));
    assert!(loaded.elements[0].style.extra.contains_key("future_style"));
    assert!(
        loaded.elements[0]
            .time
            .as_ref()
            .unwrap()
            .extra
            .contains_key("future_time")
    );

    store.save(&mut loaded).unwrap();
    let raw2 = store.load_raw_json(&id).unwrap();
    for key in [
        "future_top",
        "future_bg",
        "future_focal",
        "future_fonts",
        "future_canvas",
        "future_el",
        "future_style",
        "future_time",
    ] {
        assert!(raw2.contains(key), "{key} was dropped:\n{raw2}");
    }
}

#[test]
fn minimal_json_gets_spec_defaults_with_notices() {
    let (project, notices) = Project::from_json_normalised("{}").unwrap();
    assert_eq!(project.schema_version, SCHEMA_VERSION);
    assert!(!project.id.is_empty());
    assert_eq!(project.name, "Untitled face");
    assert_eq!(project.watch_face_type, WATCH_FACE_TYPE);
    assert_eq!(
        (project.canvas.width, project.canvas.height),
        (CANVAS_W, CANVAS_H)
    );
    assert_eq!(project.preview_time, "10:09");
    let bg = &project.background;
    assert_eq!(bg.fit, dawatchface_core::background::FitMode::Cover);
    assert_eq!((bg.focal.x, bg.focal.y), (0.5, 0.5));
    assert_eq!(bg.blur_sigma, 0.0);
    assert_eq!(bg.darken, 0.0);
    assert_eq!(bg.colours, 24, "missing colours must default to 24");
    assert!(!bg.dither, "missing dither must default to off");
    assert_eq!(bg.fallback_colour, "#000000");
    assert_eq!(bg.image, None);
    assert_eq!(project.fonts.face_font, BUILTIN_BOLD);
    assert!(project.elements.is_empty());
    assert_eq!(project.compatibility(), Compatibility::Supported);
    assert!(!notices.is_empty(), "missing id should be reported");
    assert!(notices.iter().any(|n| n.to_lowercase().contains("id")));

    // Only the missing id needs repair: normalising again is a no-op.
    let mut p2 = project.clone();
    assert!(p2.normalise().is_empty());
}

#[test]
fn normalisation_clamps_and_reports_every_repair() {
    let raw = r##"{
        "schema_version": 0,
        "id": "",
        "name": "   ",
        "canvas": {"width": 100, "height": 100},
        "preview_time": "25:99",
        "background": {
            "image": "../outside.png",
            "fit": "cover",
            "focal": {"x": 2.5, "y": -1.0},
            "blur_sigma": 100.0,
            "darken": -0.2,
            "colours": 200,
            "dither": true,
            "fallback_colour": "not-a-colour"
        },
        "fonts": {
            "face_font": "font:missing",
            "custom": [
                {"id": "", "name": "", "file": "assets/fonts/a.ttf", "sha256": "aaaaaaaaaaaa"},
                {"id": "", "name": "", "file": "assets/fonts/a.ttf", "sha256": "aaaaaaaaaaaa"},
                {"id": "font:bad", "name": "Bad", "file": "../escape.ttf", "sha256": "bbbb"},
                {"id": "font:ok", "name": "Ok", "file": "assets/fonts/ok.ttf", "sha256": "cccc"}
            ]
        },
        "elements": [
            {"id": "dup", "kind": "digital_time", "name": "", "x": -5, "y": 9999,
             "style": {"size_px": 999, "colour": "zzz", "font": "font:missing"},
             "time": null},
            {"id": "dup", "kind": "digital_time", "name": "B", "x": 10, "y": 20,
             "style": {"size_px": 4, "colour": "#abc", "font": "font:ok"},
             "time": {"layout": "row", "digit_gap": 500, "colon_gap": 500}},
            {"id": "other", "kind": "steps", "name": "Steps", "x": 0, "y": 0}
        ]
    }"##;
    let (p, notices) = Project::from_json_normalised(raw).unwrap();
    let all = notices.join("\n");
    let has = |s: &str| assert!(all.contains(s), "missing notice {s:?} in:\n{all}");
    has("schema version");
    has("Project id");
    has("name");
    has("100x100");
    has("Preview time");
    has("outside the project folder");
    has("focal.x");
    has("focal.y");
    has("blur");
    has("darken");
    has("colour count");
    has("Fallback colour");
    has("no id");
    has("Duplicate custom font id");
    has("path outside the project folder");
    has("Face font");
    has("no name");
    has("no time settings");
    has("digit gap");
    has("colon gap");
    has("font size");
    has("colour 'zzz'");
    has("duplicate or missing id");
    has("position (-5,9999)");

    assert_eq!(p.schema_version, SCHEMA_VERSION);
    assert_eq!(p.name, "Untitled face");
    assert!(!p.id.is_empty());
    assert_eq!((p.canvas.width, p.canvas.height), (CANVAS_W, CANVAS_H));
    assert_eq!(p.preview_time, "10:09");
    assert_eq!(p.background.image, None);
    assert_eq!((p.background.focal.x, p.background.focal.y), (1.0, 0.0));
    assert_eq!(p.background.blur_sigma, 32.0);
    assert_eq!(p.background.darken, 0.0);
    assert_eq!(p.background.colours, 64);
    assert!(p.background.dither, "explicit dither=true is kept");
    assert_eq!(p.background.fallback_colour, "#000000");
    assert_eq!(p.fonts.face_font, BUILTIN_BOLD);
    // Custom fonts: the id-less entries collapse into one (same derived id),
    // the escaping one is removed, and the valid one stays.
    assert_eq!(p.fonts.custom.len(), 1);
    assert!(p.fonts.custom.iter().all(|f| f.id != "font:bad"));
    assert_eq!(p.fonts.custom[0].id, "font:ok");

    let e1 = &p.elements[0];
    assert_eq!(e1.name, "Time");
    assert_eq!(e1.style.size_px, 240);
    assert_eq!(e1.style.colour, "#FFFFFF");
    assert_eq!(e1.style.font, None);
    assert_eq!((e1.x, e1.y), (0, CANVAS_H as i32 - 1));
    let t1 = e1.time.as_ref().unwrap();
    assert_eq!((t1.digit_gap, t1.colon_gap), (6, 22));
    assert_eq!(e1.id, "dup", "first occurrence keeps the id");

    let e2 = &p.elements[1];
    assert_ne!(e2.id, e1.id);
    assert_ne!(e2.id, "dup", "duplicate id replaced");
    assert_eq!(e2.style.size_px, 8);
    assert_eq!(
        e2.style.colour, "#AABBCC",
        "three-digit hex expanded and uppercased"
    );
    assert_eq!(e2.style.font, Some("font:ok".to_string()));
    assert_eq!(e2.time.as_ref().unwrap().digit_gap, 96);
    assert_eq!(e2.time.as_ref().unwrap().colon_gap, 96);
    // Unknown element kinds are never deleted.
    assert_eq!(p.elements.len(), 3);
    assert_eq!(p.elements[2].kind, "steps");
    // ...but they make the project read-only.
    assert!(matches!(p.compatibility(), Compatibility::ReadOnly(_)));
}

#[test]
fn new_schema_and_other_watch_types_are_read_only() {
    let mut p = Project::new("Future");
    p.schema_version = SCHEMA_VERSION + 1;
    assert!(matches!(p.compatibility(), Compatibility::ReadOnly(_)));
    let mut notices = p.normalise();
    assert!(notices.iter().any(|n| n.contains("newer")));
    assert_eq!(p.schema_version, SCHEMA_VERSION + 1, "future schema kept");
    notices.clear();

    let mut p = Project::new("Other");
    p.watch_face_type = "huawei_gt".to_string();
    assert!(matches!(p.compatibility(), Compatibility::ReadOnly(_)));
    assert!(p.normalise().is_empty());
    assert_eq!(p.watch_face_type, "huawei_gt");
}

#[test]
fn element_font_override_equal_to_face_font_is_normalised_away() {
    let mut p = Project::new("Fonts");
    let mut el = Element::new_digital_time("Time");
    el.style.font = Some("builtin:google-sans-bold".to_string()); // the default face font
    p.elements.push(el);
    let notices = p.normalise();
    assert_eq!(p.elements[0].style.font, None);
    assert!(
        notices.is_empty(),
        "redundant override is not an error: {notices:?}"
    );

    // A bundled override different from the face font is kept.
    let mut p = Project::new("Fonts 2");
    let mut el = Element::new_digital_time("Time");
    el.style.font = Some(BUILTIN_MEDIUM.to_string());
    p.elements.push(el);
    assert!(p.normalise().is_empty());
    assert_eq!(p.elements[0].style.font.as_deref(), Some(BUILTIN_MEDIUM));
}

// ---------------------------------------------------------------------------
// Store CRUD
// ---------------------------------------------------------------------------

#[test]
fn create_load_save_rename_duplicate_delete() {
    let (_dir, store) = tmp_store();
    let mut a = store.create("Alpha").unwrap();
    assert_eq!(a.name, "Alpha");
    assert!(store.project_dir(&a.id).join("project.json").exists());
    assert!(store.project_dir(&a.id).join("assets/fonts").is_dir());
    assert!(store.project_dir(&a.id).join("cache").is_dir());

    let b = store.create("Beta").unwrap();
    assert_ne!(a.id, b.id);

    let list = store.list();
    assert_eq!(list.len(), 2);
    assert!(
        list.iter()
            .all(|s| s.error.is_none() && s.thumbnail.is_none())
    );
    assert!(list.iter().any(|s| s.name == "Alpha" && s.id == a.id));
    assert!(list.iter().any(|s| s.name == "Beta" && s.id == b.id));

    // Rename.
    let renamed = store.rename(&a.id, "  Alpha Renamed  ").unwrap();
    assert_eq!(renamed.name, "Alpha Renamed");
    assert_eq!(store.load(&a.id).unwrap().project.name, "Alpha Renamed");
    let empty = store.rename(&a.id, "   ").unwrap();
    assert_eq!(empty.name, "Untitled face");
    a.name = empty.name.clone();

    // Save mutates updated_at and persists element changes.
    let fonts = FontStore::new_bundled();
    a.elements.push(new_time_element(&a, &fonts));
    store.save(&mut a).unwrap();
    let loaded = store.load(&a.id).unwrap().project;
    assert_eq!(loaded.elements.len(), 1);
    assert_eq!(loaded.updated_at, a.updated_at);

    // Duplicate: new id, " copy" suffix, copied assets and thumbnail.
    let thumb = vec![77u8; (THUMB_W * THUMB_H * 3) as usize];
    store.write_thumbnail(&a.id, &thumb).unwrap();
    let dup = store.duplicate(&a.id).unwrap();
    assert_ne!(dup.id, a.id);
    assert_eq!(dup.name, "Untitled face copy");
    assert_eq!(dup.elements.len(), 1);
    assert_eq!(dup.created_at, dup.updated_at);
    assert_eq!(store.read_thumbnail(&dup.id).as_deref(), Some(&thumb[..]));
    let dup_loaded = store.load(&dup.id).unwrap().project;
    assert_eq!(dup_loaded.id, dup.id);
    assert_eq!(dup_loaded.elements.len(), 1);
    // The source is untouched.
    assert_eq!(store.load(&a.id).unwrap().project.name, "Untitled face");

    // Delete.
    store.delete(&a.id).unwrap();
    assert!(matches!(store.load(&a.id), Err(StoreError::NotFound(_))));
    assert!(matches!(store.delete(&a.id), Err(StoreError::NotFound(_))));
    assert_eq!(store.list().len(), 2);

    // Id validation.
    assert!(matches!(
        store.load("../evil"),
        Err(StoreError::InvalidData(_))
    ));
    assert!(matches!(store.load(""), Err(StoreError::InvalidData(_))));
    assert!(matches!(
        store.load("no-such-project"),
        Err(StoreError::NotFound(_))
    ));
}

#[test]
fn list_reports_corrupt_projects_and_skips_folders_without_json() {
    let (_dir, store) = tmp_store();
    let good = store.create("Good").unwrap();

    let broken_dir = store.projects_dir().join("broken");
    fs::create_dir_all(&broken_dir).unwrap();
    fs::write(broken_dir.join("project.json"), "{ this is not json").unwrap();

    let empty_dir = store.projects_dir().join("no-json");
    fs::create_dir_all(&empty_dir).unwrap();

    // A file where a project folder would be is ignored too.
    fs::write(store.projects_dir().join("stray.txt"), "hi").unwrap();

    let list = store.list();
    assert_eq!(list.len(), 2);
    let good_entry = list.iter().find(|s| s.id == good.id).unwrap();
    assert!(good_entry.error.is_none());
    assert_eq!(good_entry.name, "Good");
    let bad = list.iter().find(|s| s.id == "broken").unwrap();
    assert!(bad.error.is_some());
    assert_eq!(bad.name, "broken");
    assert!(matches!(bad.compatibility, Compatibility::ReadOnly(_)));
    // Corrupt entries sort last.
    assert_eq!(list.last().unwrap().id, "broken");
}

#[test]
fn thumbnail_write_and_read_round_trip() {
    let (_dir, store) = tmp_store();
    let p = store.create("Thumbs").unwrap();
    assert_eq!(store.read_thumbnail(&p.id), None);

    let mut thumb = vec![0u8; (THUMB_W * THUMB_H * 3) as usize];
    for (i, v) in thumb.iter_mut().enumerate() {
        *v = (i * 31 % 256) as u8;
    }
    store.write_thumbnail(&p.id, &thumb).unwrap();
    assert_eq!(store.read_thumbnail(&p.id).as_deref(), Some(&thumb[..]));
    let summary = store.list().into_iter().find(|s| s.id == p.id).unwrap();
    assert!(summary.thumbnail.is_some());
    assert_eq!(summary.thumbnail.unwrap().len(), thumb.len());

    // Wrong length is rejected.
    assert!(matches!(
        store.write_thumbnail(&p.id, &thumb[..10]),
        Err(StoreError::InvalidData(_))
    ));
    // Invalid id is rejected.
    assert!(store.write_thumbnail("../x", &thumb).is_err());
    assert_eq!(store.read_thumbnail("../x"), None);
    // A corrupt thumb.png is ignored rather than failing the listing.
    fs::write(store.project_dir(&p.id).join("cache/thumb.png"), b"junk").unwrap();
    assert_eq!(store.read_thumbnail(&p.id), None);
    assert!(
        store
            .list()
            .iter()
            .find(|s| s.id == p.id)
            .unwrap()
            .thumbnail
            .is_none()
    );
}

// ---------------------------------------------------------------------------
// Imports and end-to-end compute
// ---------------------------------------------------------------------------

#[test]
fn import_background_validates_and_copies_the_file() {
    let (dir, store) = tmp_store();
    let mut p = store.create("Bg").unwrap();
    let src = dir.path().join("photo.png");
    write_png(&src, 32, 40);

    let rel = store.import_background(&p.id, &src).unwrap();
    assert_eq!(rel, "assets/background.png");
    let copied = store.project_dir(&p.id).join(&rel);
    assert_eq!(fs::read(&copied).unwrap(), fs::read(&src).unwrap());

    // JPEG keeps its .jpg extension.
    let mut jpg_bytes = Vec::new();
    let img =
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(8, 8, image::Rgb([1, 2, 3])));
    img.write_to(
        &mut std::io::Cursor::new(&mut jpg_bytes),
        image::ImageFormat::Jpeg,
    )
    .unwrap();
    let jpg = dir.path().join("photo.jpeg");
    fs::write(&jpg, &jpg_bytes).unwrap();
    let rel = store.import_background(&p.id, &jpg).unwrap();
    assert_eq!(rel, "assets/background.jpg");

    // Garbage and missing files are rejected and nothing is written.
    let bad = dir.path().join("notes.png");
    fs::write(&bad, b"not an image").unwrap();
    assert!(matches!(
        store.import_background(&p.id, &bad),
        Err(StoreError::InvalidData(_))
    ));
    assert!(matches!(
        store.import_background(&p.id, &dir.path().join("nope.png")),
        Err(StoreError::Io(_))
    ));
    assert!(matches!(
        store.import_background("no-such-project", &src),
        Err(StoreError::NotFound(_))
    ));

    // Applying the import resets the background settings for the new image.
    ProjectStore::reset_background_for_import(&mut p, rel.clone());
    assert_eq!(p.background.image.as_deref(), Some(rel.as_str()));
    assert_eq!(p.background.colours, 24);
    assert!(!p.background.dither);
    assert_eq!(p.background.fallback_colour, "#000000");
    let loaded = store.load_background_source(&p).unwrap().unwrap();
    assert_eq!(loaded.dimensions(), (8, 8));
}

#[test]
fn import_font_dedupes_by_content_and_rejects_bad_files() {
    let (dir, store) = tmp_store();
    let mut p = store.create("Fonts").unwrap();
    let bold_src = assets_dir().join("fonts/GoogleSans-Bold.ttf");
    let bold_bytes = fs::read(&bold_src).unwrap();
    let sha = sha256_hex(&bold_bytes);

    let a = dir.path().join("MyFont.ttf");
    fs::write(&a, &bold_bytes).unwrap();
    let f1 = store.import_font(&p.id, &a).unwrap();
    assert_eq!(f1.id, format!("font:{}", &sha[..12]));
    assert_eq!(f1.sha256, sha);
    assert_eq!(f1.name, "MyFont");
    assert_eq!(f1.file, format!("assets/fonts/{sha}.ttf"));
    let dest = store.project_dir(&p.id).join(&f1.file);
    assert_eq!(fs::read(&dest).unwrap(), bold_bytes);

    // Same content with a different name dedupes to the same asset + id.
    let b = dir.path().join("Copy of font.ttf");
    fs::write(&b, &bold_bytes).unwrap();
    let f2 = store.import_font(&p.id, &b).unwrap();
    assert_eq!(f2.id, f1.id);
    assert_eq!(f2.file, f1.file);
    assert_eq!(f2.name, "Copy of font");
    assert_eq!(
        fs::read_dir(store.project_dir(&p.id).join("assets/fonts"))
            .unwrap()
            .count(),
        1
    );

    // Invalid font data and unsupported extensions are rejected.
    let bad = dir.path().join("bad.ttf");
    fs::write(&bad, b"not a font at all").unwrap();
    assert!(matches!(
        store.import_font(&p.id, &bad),
        Err(StoreError::Font(_))
    ));
    let wrong_ext = dir.path().join("font.woff2");
    fs::write(&wrong_ext, &bold_bytes).unwrap();
    assert!(matches!(
        store.import_font(&p.id, &wrong_ext),
        Err(StoreError::Font(_))
    ));
    assert!(matches!(
        store.import_font(&p.id, &dir.path().join("missing.ttf")),
        Err(StoreError::Io(_))
    ));
    assert!(matches!(
        store.import_font("no-such-project", &a),
        Err(StoreError::NotFound(_))
    ));

    // The font store picks up the imported font; missing files are skipped.
    p.fonts.custom.push(f1.clone());
    p.fonts.custom.push(dawatchface_core::project::CustomFont {
        id: "font:ghost".into(),
        name: "Ghost".into(),
        file: "assets/fonts/ghost.ttf".into(),
        sha256: "0".repeat(64),
        extra: Default::default(),
    });
    let fonts = store.load_fonts(&p);
    assert!(fonts.contains(&f1.id));
    assert!(!fonts.contains("font:ghost"));
    assert!(fonts.contains(BUILTIN_BOLD));
}

#[test]
fn store_compute_runs_the_face_pipeline_and_caches_the_thumbnail() {
    let (_dir, store) = tmp_store();
    let mut p = store.create("Pipeline").unwrap();
    let fonts = FontStore::new_bundled();
    p.elements.push(new_time_element(&p, &fonts));
    store.save(&mut p).unwrap();

    let comp = store.compute(&p, (10, 9));
    assert!(comp.issues.is_empty(), "{:?}", comp.issues);
    let pack = comp.pack_bytes().expect("pack built");
    assert_eq!(comp.stats.total_bytes, pack.len());
    let parsed = dawatchface_core::pack::parse_pack(pack).unwrap();
    assert_eq!(parsed.elements.len(), 1);

    store.write_thumbnail(&p.id, &comp.thumb_rgb).unwrap();
    let list = store.list();
    let entry = list.iter().find(|s| s.id == p.id).unwrap();
    assert_eq!(entry.element_count, 1);
    assert_eq!(entry.thumbnail.as_deref(), Some(&comp.thumb_rgb[..]));

    // A project whose image asset has vanished reports MissingBackground via
    // the store's compute as well.
    p.background.image = Some("assets/background.png".to_string());
    let comp = store.compute(&p, (10, 9));
    assert!(
        comp.issues
            .iter()
            .any(|i| i.code == IssueCode::MissingBackground)
    );
    assert!(comp.pack.is_none());
}

#[test]
fn compute_matches_direct_call_for_imported_background() {
    let (dir, store) = tmp_store();
    let mut p = store.create("With bg").unwrap();
    let src = dir.path().join("bg.png");
    write_png(&src, 96, 128);
    let rel = store.import_background(&p.id, &src).unwrap();
    ProjectStore::reset_background_for_import(&mut p, rel);
    p.background.blur_sigma = 4.0;
    p.background.colours = 16;

    let fonts = FontStore::new_bundled();
    p.elements.push(new_time_element(&p, &fonts));
    store.save(&mut p).unwrap();
    let source = store.load_background_source(&p).unwrap().unwrap();
    let direct = compute_face(&FaceInputs {
        project: &p,
        fonts: &fonts,
        background_source: Some(&source),
        preview_time: (10, 9),
    });
    let via_store = store.compute(&p, (10, 9));
    assert_eq!(direct.face_rgb, via_store.face_rgb);
    assert_eq!(direct.thumb_rgb, via_store.thumb_rgb);
    assert_eq!(direct.pack, via_store.pack);
    assert_eq!(direct.issues.len(), via_store.issues.len());
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

#[test]
fn settings_round_trip_and_corrupt_settings_fall_back() {
    let (_dir, store) = tmp_store();
    let defaults = store.load_settings();
    assert_eq!(defaults, AppSettings::default());
    assert_eq!(defaults.window_width, 1320.0);
    assert_eq!(defaults.window_height, 880.0);
    assert_eq!(defaults.sidebar_width, 340.0);
    assert_eq!(defaults.zoom_mode, "fit");
    assert!(defaults.background_expanded && defaults.elements_expanded && defaults.fonts_expanded);
    assert!(defaults.projects_expanded);
    assert_eq!(defaults.last_export_dir, None);

    let mut s = AppSettings {
        window_width: 1600.0,
        window_height: 1000.0,
        maximized: true,
        sidebar_width: 400.0,
        fonts_expanded: false,
        last_export_dir: Some("C:\\exports".to_string()),
        last_import_dir: Some("C:\\imports".to_string()),
        zoom_mode: "1.5".to_string(),
        ..AppSettings::default()
    };
    s.extra
        .insert("future_setting".into(), serde_json::json!({"k": "v"}));
    store.save_settings(&s).unwrap();
    let text = fs::read_to_string(store.settings_path()).unwrap();
    assert!(text.ends_with("\n"));
    let loaded = store.load_settings();
    assert_eq!(loaded, s);
    assert!(loaded.extra.contains_key("future_setting"));

    // Unknown/missing fields use defaults; corrupt JSON yields defaults.
    fs::write(
        store.settings_path(),
        r#"{"window_width": 900.0, "unknown": 1}"#,
    )
    .unwrap();
    let partial = store.load_settings();
    assert_eq!(partial.window_width, 900.0);
    assert_eq!(partial.window_height, 880.0);
    assert!(partial.extra.contains_key("unknown"));
    fs::write(store.settings_path(), "{ broken").unwrap();
    assert_eq!(store.load_settings(), AppSettings::default());
}
