//! Keeps `skills/pixctl/SKILL.md` in step with the command line: runs its
//! commands, and compares its table with the checks that exist.

use assert_cmd::Command;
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
}

#[test]
fn options_named_in_the_text_exist() {
    let dir = project();
    let help: String = ["inspect", "fit", "check"]
        .map(|command| run(dir.path(), &format!("pixctl {command} --help")).1)
        .concat();
    let words: Vec<&str> = help.split_whitespace().collect();
    let options: Vec<&str> = SKILL
        .split('`')
        .skip(1)
        .step_by(2)
        .flat_map(str::split_whitespace)
        .filter(|word| word.starts_with("--"))
        .collect();
    assert!(options.contains(&"--font-px"), "{options:?}");
    for option in options {
        assert!(words.contains(&option), "no option {option}");
    }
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
fn the_width_advice_matches_fit() {
    let dir = project();
    for (width, fitted) in [(766, 800), (767, 801)] {
        let original = dir.path().join("incoming/wide.png");
        image::RgbImage::from_pixel(width, 60, image::Rgb([255; 3]))
            .save(original)
            .unwrap();
        assert_eq!(
            run(dir.path(), "pixctl fit incoming/wide.png --out docs").0,
            0
        );
        let result = image::open(dir.path().join("docs/wide.png")).unwrap();
        assert_eq!(result.width(), fitted);
    }
    assert!(SKILL.contains("766 ÷ width") && SKILL.contains("width of 766 px"));
}
