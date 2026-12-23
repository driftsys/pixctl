//! Keeps `skills/pixctl/SKILL.md` in step with the command line: runs its
//! commands, and compares its table with the checks that exist.

use assert_cmd::Command;
use pixctl::contract::{COLUMN, MIN_FONT_PX};
use std::path::Path;
use tempfile::TempDir;

const SKILL: &str = include_str!("../skills/pixctl/SKILL.md");
const IMAGE: &str = "tests/fixtures/diagrams/png/d2-architecture-12.png";

/// A directory with the original image that the skill names.
fn project() -> TempDir {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir(dir.path().join("incoming")).unwrap();
    std::fs::copy(IMAGE, dir.path().join("incoming/flow.png")).unwrap();
    dir
}

/// Runs a `pixctl` command line without quotes in `dir`; returns its exit code
/// and stdout.
fn run(dir: &Path, line: &str) -> (i32, String) {
    let args = line.strip_prefix("pixctl ").expect(line);
    let out = Command::cargo_bin("pixctl")
        .unwrap()
        .args(args.split_whitespace())
        .current_dir(dir)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

/// The command lines of the first `sh` block.
fn steps() -> Vec<&'static str> {
    let block = SKILL.split("```sh").nth(1).unwrap();
    block
        .split("```")
        .next()
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

#[test]
fn commands_of_the_steps_pass_on_a_good_image() {
    let dir = project();
    let starts = ["pixctl inspect ", "pixctl fit ", "pixctl check "];
    assert_eq!(steps().len(), starts.len());
    for (line, start) in steps().iter().zip(starts) {
        assert!(line.starts_with(start), "expected `{start}`, got `{line}`");
        let (code, out) = run(dir.path(), line);
        assert_eq!(code, 0, "{line}\n{out}");
    }
    // The text by which the skill recognises a fitted image.
    let (_, out) = run(dir.path(), steps()[2]);
    assert!(out.contains("frame and padding present"));
    assert!(SKILL.contains("`frame and padding present`"));
}

/// The options that the help of `command` defines, without its examples.
fn options(command: &str) -> Vec<String> {
    let (code, help) = run(Path::new("."), &format!("pixctl {command} --help"));
    assert_eq!(code, 0, "no command {command}");
    help.lines()
        .filter_map(|line| line.trim().strip_prefix("-h, ").or(Some(line.trim())))
        .filter(|line| line.starts_with("--"))
        .map(|line| line.split_whitespace().next().unwrap().to_string())
        .collect()
}

#[test]
fn commands_and_options_in_the_skill_exist() {
    let commands = ["inspect", "fit", "check"];
    let mut options_seen = Vec::new();
    for part in SKILL.split(['`', '\n']).map(str::trim) {
        let mut words = part.strip_prefix("pixctl ").unwrap_or(part).split(' ');
        let first = words.next().unwrap();
        let known = if part.starts_with("pixctl ") || commands.contains(&first) {
            options(first)
        } else if first.starts_with("--") && first != "---" {
            options_seen.push(first);
            commands.map(options).concat()
        } else {
            continue;
        };
        for option in part.split(' ').filter(|word| word.starts_with("--")) {
            assert!(known.iter().any(|k| k == option), "{part}: {option}");
        }
    }
    assert!(options_seen.contains(&"--font-px") && options_seen.contains(&"--strict"));
}

#[test]
fn the_table_lists_exactly_the_checks_that_exist() {
    let dir = project();
    let json = run(dir.path(), "pixctl check --json incoming/flow.png").1;
    let json: serde_json::Value = serde_json::from_str(&json).unwrap();
    let mut real: Vec<&str> = json["results"][0]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|check| check["check"].as_str().unwrap())
        .collect();
    let table = SKILL.split("## Fix a failure").nth(1).unwrap();
    let mut listed: Vec<&str> = table
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split('`').next())
        .collect();
    real.sort_unstable();
    listed.sort_unstable();
    assert_eq!(listed, real);
}

/// The skill says that a content width of 766 px fills the column, and that
/// `fit` does not make a wide image smaller.
#[test]
fn the_width_advice_matches_fit_and_the_contract() {
    let dir = project();
    for (width, fitted) in [(766, COLUMN), (767, COLUMN + 1), (1500, 1534)] {
        let original = dir.path().join("incoming/wide.png");
        image::RgbImage::from_pixel(width, 60, image::Rgb([255; 3]))
            .save(original)
            .unwrap();
        let (code, _) = run(dir.path(), "pixctl fit incoming/wide.png --out docs");
        assert_eq!(code, 0);
        let result = image::open(dir.path().join("docs/wide.png")).unwrap();
        assert_eq!(result.width(), fitted);
    }
    assert!(SKILL.contains("`font size × 766 ÷ width`") && SKILL.contains("width of 766 px"));
    assert!(SKILL.contains(&format!("- {MIN_FONT_PX} or more: resize a copy")));
    assert!(SKILL.contains(&format!("- Less than {MIN_FONT_PX}: resizing cannot help")));
}
