//! The font estimate on the screenshots of `tests/fixtures/screenshots`, whose
//! text sizes are known exactly. The set is small and chosen, so this records
//! the present estimates, with their known errors. The accuracy gate is in
//! `diagram_corpus.rs`.
//!
//! When an estimate changes, also update the README of the screenshots and
//! AD-0011, which name the results.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use pixctl::contract::MIN_FONT_PX;
use pixctl::font::{estimate, Confidence};
use pixctl::load::flatten_to_gray;
use serde::Deserialize;

/// Name, font, text size and estimate in pixels of each screenshot.
const SCREENSHOTS: [(&str, &str, f32, f32); 20] = [
    ("settings-dialog", "Segoe UI", 12.0, 12.0),
    ("error-dialog", "Segoe UI", 14.0, 13.3),
    ("issue-list", "Segoe UI", 14.0, 13.3),
    ("file-list", "Segoe UI", 9.0, 9.3),
    ("test-report-dark", "Segoe UI", 13.0, 13.3),
    ("properties-scaled", "Segoe UI", 18.0, 18.6),
    ("requirements-table", "Calibri", 12.0, 10.7),
    ("memo", "Calibri", 14.0, 13.3),
    ("schedule", "Calibri", 11.0, 9.3),
    ("slide-text", "Calibri", 18.0, 16.0),
    ("budget-scaled", "Calibri", 15.0, 12.0),
    ("source-code", "Consolas", 14.0, 13.3),
    ("source-code-dark", "Consolas", 12.0, 12.0),
    ("build-log-dark", "Consolas", 13.0, 12.0),
    ("config-diff", "Consolas", 12.0, 10.7),
    ("terminal-small", "Consolas", 10.0, 9.3),
    ("old-tool-options", "Tahoma", 11.0, 11.3),
    ("signal-list", "Tahoma", 13.0, 13.3),
    ("help-page", "Verdana", 12.0, 12.7),
    ("web-form", "Arial", 16.0, 16.0),
];

#[derive(Deserialize)]
struct Manifest {
    image: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    file: String,
    px: f32,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/screenshots")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

/// The names of the files in `dir`, without their extension.
fn stems(dir: &str) -> BTreeSet<String> {
    let files = std::fs::read_dir(root().join(dir)).unwrap();
    files
        .map(|file| file.unwrap().path())
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_string())
        .collect()
}

/// The label is the font size of the page times the display scale, and the
/// image has the size of the window times the scale.
#[test]
fn labels_and_images_match_the_pages() {
    let names: BTreeSet<String> = SCREENSHOTS.iter().map(|s| s.0.to_string()).collect();
    assert_eq!(stems("png"), names);
    assert_eq!(stems("src"), names);
    let manifest: Manifest = toml::from_str(&read("manifest.toml")).unwrap();
    let shots = read("shots.csv");
    let shots: Vec<&str> = shots.lines().skip(1).collect();
    assert_eq!(manifest.image.len(), SCREENSHOTS.len());
    assert_eq!(shots.len(), SCREENSHOTS.len());
    let rows = manifest.image.iter().zip(shots).zip(SCREENSHOTS);
    for ((entry, shot), (name, font, label, _)) in rows {
        assert_eq!(entry.file, format!("png/{name}.png"));
        assert_eq!(entry.px, label, "{name}");
        let shot: Vec<&str> = shot.split(',').collect();
        assert_eq!(shot[0], name);
        let [width, height, scale] = [1, 2, 3].map(|i| shot[i].parse::<f32>().unwrap());
        let page = read(&format!("src/{name}.html"));
        let css = format!("font: {}px \"{font}\";", label / scale);
        assert!(page.contains(&css), "{name}: {css}");
        let size = [width, height].map(|side| (side * scale).round() as u32);
        let image = image::image_dimensions(root().join(&entry.file)).unwrap();
        assert_eq!([image.0, image.1], size, "{name}");
    }
}

#[test]
fn estimates_are_as_recorded() {
    for (name, _, _, expected) in SCREENSHOTS {
        let image = image::open(root().join(format!("png/{name}.png"))).unwrap();
        let est = estimate(&flatten_to_gray(&image.to_rgba8()));
        assert_eq!(est.confidence, Confidence::High, "{name}");
        let px = est.px.unwrap();
        assert_eq!(format!("{px:.1}"), format!("{expected:.1}"), "{name}");
    }
}

/// AD-0011 names the readable screenshots that read below the limit.
#[test]
fn readable_text_below_the_limit_is_calibri_or_consolas() {
    const LIMIT: f32 = MIN_FONT_PX as f32;
    let names = |keep: fn(f32, f32) -> bool| -> Vec<&str> {
        let kept = SCREENSHOTS.iter().filter(|s| keep(s.2, s.3));
        kept.map(|s| s.0).collect()
    };
    assert_eq!(
        names(|label, px| label >= LIMIT && px < LIMIT),
        ["requirements-table", "schedule", "config-diff"]
    );
    // No small text passes.
    assert!(names(|label, px| label < LIMIT && px >= LIMIT).is_empty());
}
