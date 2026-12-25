//! Optional fixture-corpus checks: the confirmed and Material You packs must
//! validate clean, and store-sourced research packs must be parsed without
//! panicking and rejected by the old-v3 validator.
//!
//! These tests are ignored by default because the fixture packs are not part
//! of the published source tree. They expect a `test-faces/` folder next to
//! the workspace root and can be run with `cargo test --workspace -- --include-ignored`.

mod common;

use dawatchface_core::fsutil::sha256_hex;
use dawatchface_core::pack::{ParsedElement, parse_pack, validate_old_v3};
use dawatchface_core::render::compose_pack;
use std::path::{Path, PathBuf};

fn test_faces_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("test-faces")
}

fn parses(bytes: &[u8]) -> bool {
    parse_pack(bytes).is_ok()
}

#[test]
#[ignore = "requires optional external fixtures in test-faces/"]
fn confirmed_and_material_you_packs_validate_clean() {
    let dir = test_faces_dir();
    let expected: [(&str, &str, [u8; 4]); 4] = [
        (
            "black_time.bin",
            "d8b73798d5d3d02be39a0c17f9a6409aea71b6187b8543995da003a1596f144d",
            [0, 0, 0, 0],
        ),
        (
            "material_you.bin",
            "363983bdfc43e70d6978998049fc8fdcc1023ac2b4e9b0e206ae5c3be37c9583",
            [0, 0, 0, 0],
        ),
        (
            "material_you_black_gray.bin",
            "284b283bdd1a26774ed0ff58000b8458ea7ddcc75638d179c43be09182c5b3c5",
            [0, 0, 1, 1],
        ),
        (
            "material_you_blue.bin",
            "d473aeb26b4291482de2c037470b7fc0970d11ce416dbfe1826c1f442f4974bf",
            [0, 0, 1, 1],
        ),
    ];
    for (name, sha, tables) in expected {
        let bytes = std::fs::read(dir.join(name)).unwrap_or_else(|_| panic!("missing {name}"));
        assert_eq!(sha256_hex(&bytes), sha, "{name} fingerprint");
        assert!(parses(&bytes), "{name} parses");
        let issues = validate_old_v3(&bytes);
        assert!(
            issues.is_empty(),
            "{name} should validate clean: {}",
            dawatchface_core::pack::describe_validation(&issues)
        );
        let parsed = parse_pack(&bytes).unwrap();
        assert_eq!(parsed.tables.len(), 4, "{name}");
        assert_eq!(parsed.section_off, 412, "{name}");
        assert_eq!(parsed.bg_off, 420, "{name}");
        match &parsed.elements[0] {
            ParsedElement::DigitalTime(t) => {
                assert_eq!(t.tables, tables, "{name} table flags");
                assert!(t.reserved.iter().all(|&b| b == 0), "{name}");
            }
            other => panic!("{name}: unexpected element {other:?}"),
        }
        // Pack-derived composition works for 10:09 and differs from 10:10
        // (the last digit changes).
        let a = compose_pack(&bytes, 10, 9).unwrap();
        let b = compose_pack(&bytes, 10, 8).unwrap();
        assert_eq!(a.rgb.len(), 240 * 296 * 3, "{name}");
        assert_ne!(a.rgb, b.rgb, "{name}: minutes must change the face");
    }
}

#[test]
#[ignore = "requires optional external fixtures in test-faces/"]
fn material_you_cells_are_83x90() {
    let bytes = std::fs::read(test_faces_dir().join("material_you.bin")).unwrap();
    let parsed = parse_pack(&bytes).unwrap();
    for (ti, t) in parsed.tables.iter().enumerate() {
        let want = if ti == 0 { (83, 90) } else { (8, 12) };
        for (d, g) in t.glyphs.iter().enumerate() {
            assert_eq!((g.w, g.h), want, "table {ti} digit {d}");
        }
    }
}

#[test]
#[ignore = "requires optional external fixtures in test-faces/"]
fn store_corpus_is_rejected_by_old_v3_validator() {
    let corpus = test_faces_dir().join("corpus");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&corpus)
        .expect("corpus folder")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "bin").unwrap_or(false))
        .collect();
    files.sort();
    assert_eq!(files.len(), 20, "corpus fixture count");
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        // Never panics; the validator either reports a parse error or old-v3
        // rule violations (store packs use a different layout).
        let issues = validate_old_v3(&bytes);
        assert!(!issues.is_empty(), "{name} must not pass the old-v3 gate");
        // The permissive parser may succeed or return a structured error.
        let _ = parse_pack(&bytes);
    }
}

#[test]
#[ignore = "requires optional external fixtures in test-faces/"]
fn legacy_debug_packs_report_issues() {
    let dir = test_faces_dir();
    for name in ["minimal_time.bin", "minimal_time_v2.bin"] {
        let bytes = std::fs::read(dir.join(name)).unwrap();
        // These early debug builds are rejected (minimal_time.bin does not
        // even parse: its background pointer is 0).
        let issues = validate_old_v3(&bytes);
        assert!(!issues.is_empty(), "{name} is an old debug build");
    }
    // 31833_custom.bin parses with 3 tables and many unsupported elements;
    // the old-v3 gate rejects it.
    let bytes = std::fs::read(dir.join("31833_custom.bin")).unwrap();
    let parsed = parse_pack(&bytes).unwrap();
    assert_eq!(parsed.tables.len(), 3);
    assert_eq!(parsed.elements.len(), 10);
    let issues = validate_old_v3(&bytes);
    assert!(
        issues
            .iter()
            .any(|i| i.code.as_str() == "element_not_supported")
    );
    assert!(issues.iter().any(|i| i.code.as_str() == "table_count"));
}

#[test]
fn compose_rejects_non_time_elements() {
    // Turn the only element into an unsupported 0x15 element; the pack still
    // parses, but composing it for preview must fail rather than guess.
    let (mut b, _) = common::simple_pack();
    for x in &mut b[374..412] {
        *x = 0;
    }
    b[374] = 0x01;
    b[375] = 0x15;
    let parsed = parse_pack(&b).unwrap();
    assert!(matches!(
        parsed.elements[0],
        ParsedElement::Other { tag: 0x15, .. }
    ));
    assert!(compose_pack(&b, 10, 9).is_err());
}
