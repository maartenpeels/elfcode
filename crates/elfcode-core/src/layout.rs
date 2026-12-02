//! Where a solutions crate keeps its files, relative to the crate root:
//! solutions in `src/y{YYYY}/day{DD}.rs`, puzzle data in `data/{YYYY}/{DD}/`.
//!
//! The directory mixes two kinds of file. The puzzle text and input are
//! downloaded, can be fetched again, and must not be published. The
//! examples are written by hand and belong in version control.

use camino::Utf8PathBuf;

use crate::{Day, PuzzleId};

pub const SRC_DIR: &str = "src";
pub const DATA_DIR: &str = "data";
pub const INPUT_FILE: &str = "input.txt";
pub const PUZZLE_FILE: &str = "puzzle.md";
pub const EXAMPLES_FILE: &str = "examples.toml";
pub const SUBMISSIONS_FILE: &str = "submissions.toml";

/// The file holding a day's solution, like `src/y2026/day03.rs`.
#[must_use]
pub fn source_file(puzzle: PuzzleId) -> Utf8PathBuf {
    Utf8PathBuf::from(SRC_DIR)
        .join(format!("y{}", puzzle.year()))
        .join(format!("day{:02}.rs", puzzle.day()))
}

#[must_use]
pub fn puzzle_dir(puzzle: PuzzleId) -> Utf8PathBuf {
    Utf8PathBuf::from(DATA_DIR)
        .join(puzzle.year().to_string())
        .join(format!("{:02}", puzzle.day()))
}

#[must_use]
pub fn input_file(puzzle: PuzzleId) -> Utf8PathBuf {
    puzzle_dir(puzzle).join(INPUT_FILE)
}

#[must_use]
pub fn puzzle_file(puzzle: PuzzleId) -> Utf8PathBuf {
    puzzle_dir(puzzle).join(PUZZLE_FILE)
}

#[must_use]
pub fn examples_file(puzzle: PuzzleId) -> Utf8PathBuf {
    puzzle_dir(puzzle).join(EXAMPLES_FILE)
}

/// The module, inside its year module, that holds a day's generated example
/// tests, like `day03_examples`.
#[must_use]
pub fn examples_module(day: Day) -> String {
    format!("day{day:02}_examples")
}

/// A `cargo test` filter that selects one day's example tests and no others,
/// like `y2026::day03_examples::`.
#[must_use]
pub fn examples_test_filter(puzzle: PuzzleId) -> String {
    format!("y{}::{}::", puzzle.year(), examples_module(puzzle.day()))
}

/// The log of answers sent to the site. Kept in version control: it holds
/// the star status and the guardrail history, and no puzzle text.
#[must_use]
pub fn submissions_file(puzzle: PuzzleId) -> Utf8PathBuf {
    puzzle_dir(puzzle).join(SUBMISSIONS_FILE)
}

/// The `.gitignore` patterns for a solutions crate.
///
/// They name the downloaded files rather than the whole data directory, so
/// the examples stay tracked.
#[must_use]
pub fn gitignore_patterns() -> [String; 2] {
    [INPUT_FILE, PUZZLE_FILE].map(|file| format!("/{DATA_DIR}/**/{file}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Day, Year};

    #[test]
    fn pads_the_day_but_not_the_year() {
        let puzzle = PuzzleId::new(Year::new(2026).unwrap(), Day::new(3).unwrap()).unwrap();

        assert_eq!(source_file(puzzle), "src/y2026/day03.rs");
        assert_eq!(examples_file(puzzle), "data/2026/03/examples.toml");
        assert_eq!(examples_test_filter(puzzle), "y2026::day03_examples::");
    }

    #[test]
    fn ignores_the_downloaded_files_but_not_the_examples() {
        assert_eq!(
            gitignore_patterns(),
            ["/data/**/input.txt", "/data/**/puzzle.md"]
        );
    }
}
