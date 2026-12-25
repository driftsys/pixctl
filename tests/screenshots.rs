//! The font estimate on the screenshots of `tests/fixtures/screenshots`, whose
//! text sizes are known exactly. The set is small and chosen, so this records
//! the present results, with their known errors. The accuracy gate is in
//! `diagram_corpus.rs`.

use std::collections::BTreeSet;
use std::path::Path;

use pixctl::font::{estimate, Confidence};
use pixctl::load::flatten_to_gray;
use serde::Deserialize;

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

struct Reading {
    name: String,
    calibri: bool,
    label: f32,
    px: f32,
}

/// The estimate of each screenshot. Each one must be confident.
fn readings() -> Vec<Reading> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/screenshots");
    let text = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let manifest: Manifest = toml::from_str(&text("manifest.toml")).unwrap();
    manifest
        .image
        .iter()
        .map(|entry| {
            let name = Path::new(&entry.file).file_stem().unwrap();
            let name = name.to_str().unwrap().to_string();
            let image = image::open(root.join(&entry.file)).unwrap().to_rgba8();
            let est = estimate(&flatten_to_gray(&image));
            assert_eq!(est.confidence, Confidence::High, "{name}");
            Reading {
                calibri: text(&format!("src/{name}.html")).contains("px \"Calibri\""),
                label: entry.px,
                px: est.px.unwrap(),
                name,
            }
        })
        .collect()
}

fn names(readings: &[Reading], keep: impl Fn(&Reading) -> bool) -> BTreeSet<&str> {
    let kept = readings.iter().filter(|r| keep(r));
    kept.map(|r| r.name.as_str()).collect()
}

#[test]
fn every_screenshot_has_a_page_and_a_label() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/screenshots");
    let stems = |dir: &str| -> BTreeSet<String> {
        let files = std::fs::read_dir(root.join(dir)).unwrap();
        files
            .map(|f| f.unwrap().path().file_stem().unwrap().to_owned())
            .map(|stem| stem.into_string().unwrap())
            .collect()
    };
    let labelled: BTreeSet<String> = readings().into_iter().map(|r| r.name).collect();
    assert_eq!(labelled.len(), 20);
    assert_eq!(stems("png"), labelled);
    assert_eq!(stems("src"), labelled);
}

#[test]
fn only_calibri_reads_more_than_two_pixels_wrong() {
    let readings = readings();
    let wrong = names(&readings, |r| (r.px - r.label).abs() > 2.0);
    assert_eq!(wrong, BTreeSet::from(["budget-scaled", "slide-text"]));
    assert_eq!(names(&readings, |r| r.calibri).len(), 5);
    let other = names(&readings, |r| !r.calibri && (r.px - r.label).abs() > 1.5);
    assert_eq!(other, BTreeSet::new());
}

/// An estimate that is too large would let small text pass.
#[test]
fn no_screenshot_reads_much_too_large() {
    let readings = readings();
    assert_eq!(names(&readings, |r| r.px - r.label > 1.0), BTreeSet::new());
}

#[test]
fn screenshots_below_the_limit() {
    const LIMIT: f32 = 11.0;
    let readings = readings();
    let small = names(&readings, |r| r.label < LIMIT);
    assert_eq!(small, BTreeSet::from(["file-list", "terminal-small"]));
    // Readable text that reads too small: Calibri and Consolas have short
    // ascenders.
    let short = BTreeSet::from(["config-diff", "requirements-table", "schedule"]);
    let below = names(&readings, |r| r.px < LIMIT);
    assert_eq!(below, small.union(&short).copied().collect());
}
