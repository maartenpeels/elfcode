use std::io;
use std::process::{Command, ExitStatus};

use camino::Utf8PathBuf;
use elfcode_core::{PuzzleId, layout};
use jiff::civil::Date;
use thiserror::Error;

use crate::cli::{ResolveError, TestArgs};
use crate::project::{self, Project};

#[derive(Debug, Error)]
pub enum TestError {
    #[error(transparent)]
    Puzzle(#[from] ResolveError),
    #[error("{0} does not exist; create it with `cargo elfcode scaffold`")]
    NoSolution(Utf8PathBuf),
    #[error("{0} does not exist, so the day has no examples to check")]
    NoExamples(Utf8PathBuf),
    #[error("could not start cargo")]
    Spawn(#[source] io::Error),
    #[error("the examples did not build or pass ({0}); see the output above")]
    Failed(ExitStatus),
}

/// Runs `cargo test` on one day's example tests, with cargo's output going
/// straight to the terminal.
pub fn execute(args: &TestArgs, project: &Project, today: Date) -> Result<(), TestError> {
    let puzzle = args.puzzle.resolve(today)?;

    let source = layout::source_file(puzzle);
    if !project.path(&source).is_file() {
        return Err(TestError::NoSolution(source));
    }
    let examples = layout::examples_file(puzzle);
    if !project.path(&examples).is_file() {
        return Err(TestError::NoExamples(examples));
    }

    let status = Command::new(project::cargo())
        .args(cargo_args(puzzle))
        .current_dir(project.root())
        .status()
        .map_err(TestError::Spawn)?;

    if status.success() {
        Ok(())
    } else {
        Err(TestError::Failed(status))
    }
}

fn cargo_args(puzzle: PuzzleId) -> [String; 3] {
    [
        "test".to_owned(),
        "--".to_owned(),
        layout::examples_test_filter(puzzle),
    ]
}

#[cfg(test)]
mod tests {
    use elfcode_core::{Day, Year};

    use super::*;

    #[test]
    fn filters_on_the_day_of_the_year() {
        let puzzle = PuzzleId::new(Year::new(2024).unwrap(), Day::new(3).unwrap()).unwrap();

        assert_eq!(
            cargo_args(puzzle),
            ["test", "--", "y2024::day03_examples::"]
        );
    }
}
