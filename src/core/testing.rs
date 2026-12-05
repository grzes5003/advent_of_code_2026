use std::fmt::Debug;
use std::path::PathBuf;

use super::day::Day;
use super::error::Result;
use super::input::{InputLoader, InputSource, normalize_newlines};

/// Parses `input` and runs Part 1 of `D`.
pub fn solve_part1<D: Day>(input: &str) -> Result<D::Output1> {
    let normalized = normalize_newlines(input);
    let parsed = D::parse(&normalized)?;
    D::part1(&parsed)
}

/// Parses `input` and runs Part 2 of `D`.
pub fn solve_part2<D: Day>(input: &str) -> Result<D::Output2> {
    let normalized = normalize_newlines(input);
    let parsed = D::parse(&normalized)?;
    D::part2(&parsed)
}

/// Asserts that `D::part1` produces `expected` for the given raw example input.
///
/// Panics with a clear error message if parsing fails, Part 1 returns an error,
/// or the answer does not match `expected`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "by-value expected argument keeps call sites ergonomic for numeric answers"
)]
pub fn assert_part1<D: Day>(input: &str, expected: D::Output1)
where
    D::Output1: PartialEq + Debug,
{
    let actual = solve_part1::<D>(input)
        .unwrap_or_else(|err| panic!("Day {:02} Part 1 failed: {err}", D::NUMBER));
    assert_eq!(actual, expected, "Day {:02} Part 1 mismatch", D::NUMBER);
}

/// Asserts that `D::part2` produces `expected` for the given raw example input.
///
/// Panics with a clear error message if parsing fails, Part 2 returns an error,
/// or the answer does not match `expected`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "by-value expected argument keeps call sites ergonomic for numeric answers"
)]
pub fn assert_part2<D: Day>(input: &str, expected: D::Output2)
where
    D::Output2: PartialEq + Debug,
{
    let actual = solve_part2::<D>(input)
        .unwrap_or_else(|err| panic!("Day {:02} Part 2 failed: {err}", D::NUMBER));
    assert_eq!(actual, expected, "Day {:02} Part 2 mismatch", D::NUMBER);
}

/// Loads `inputs/examples/dayXX.txt` relative to the crate root (`CARGO_MANIFEST_DIR`).
///
/// Useful when an example input is large and cleaner to keep in a file rather than
/// an inline `&str` constant.
pub fn load_example(day: u8) -> String {
    let inputs_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("inputs");
    let loader = InputLoader::new(inputs_dir);
    loader
        .load(day, &InputSource::Example)
        .unwrap_or_else(|err| panic!("failed to load example input for Day {day:02}: {err}"))
}
