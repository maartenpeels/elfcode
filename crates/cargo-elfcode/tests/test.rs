//! Runs `cargo elfcode test` against the example solutions crate, building
//! it with a nested cargo.

use std::path::Path;
use std::process::{Command, Output};

const WORKSPACE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const EXAMPLE_CRATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/solutions");

fn cargo_elfcode(args: &[&str]) -> Output {
    let config = tempfile::tempdir().unwrap();

    Command::new(env!("CARGO_BIN_EXE_cargo-elfcode"))
        .arg("elfcode")
        .args(args)
        .current_dir(EXAMPLE_CRATE)
        .env("XDG_CONFIG_HOME", config.path())
        .env("APPDATA", config.path())
        .env("CARGO_TARGET_DIR", Path::new(WORKSPACE).join("target"))
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn runs_only_the_examples_of_one_day() {
    let output = cargo_elfcode(&["test", "1", "--year", "2026"]);

    let stdout = text(&output.stdout);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(
        stdout.contains("test y2026::day01_examples::example_1::part1 ... ok"),
        "{stdout}"
    );
    assert!(!stdout.contains("y2025::"), "{stdout}");
}

#[test]
fn takes_the_year_into_account() {
    let output = cargo_elfcode(&["test", "12", "--year", "2025"]);

    let stdout = text(&output.stdout);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(
        stdout.contains("test y2025::day12_examples::example_2::part2 ... ok"),
        "{stdout}"
    );
    assert!(!stdout.contains("y2026::"), "{stdout}");
}

#[test]
fn points_to_scaffold_for_a_day_without_a_solution() {
    let output = cargo_elfcode(&["test", "2", "--year", "2026"]);

    assert!(!output.status.success());
    assert!(
        text(&output.stderr).contains(
            "error: src/y2026/day02.rs does not exist; create it with `cargo elfcode scaffold`"
        ),
        "{}",
        text(&output.stderr)
    );
}
