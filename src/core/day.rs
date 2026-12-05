use std::fmt::{self, Display};
use std::marker::PhantomData;
use std::time::{Duration, Instant};

use super::error::{AocError, Result};

/// Individual puzzle part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    One,
    Two,
}

impl Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::One => f.write_str("Part 1"),
            Self::Two => f.write_str("Part 2"),
        }
    }
}

/// Which part(s) of a day to execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PartSelection {
    #[default]
    Both,
    Only(Part),
}

impl PartSelection {
    pub fn includes(self, part: Part) -> bool {
        match self {
            Self::Both => true,
            Self::Only(selected) => selected == part,
        }
    }
}

/// Core abstraction implemented by every Advent of Code day.
///
/// Each day defines:
/// - Its parsed representation (`Input`), computed once and shared by both parts
/// - Independent displayable output types for Part 1 (`Output1`) and Part 2 (`Output2`)
/// - Pure `parse`, `part1`, and `part2` functions
pub trait Day {
    /// Day number (e.g. `1` for Day 01, `0` for the demo `Day00`).
    const NUMBER: u8;

    /// Parsed representation of the puzzle input.
    type Input;

    /// Return type of Part 1.
    type Output1: Display;

    /// Return type of Part 2.
    type Output2: Display;

    /// Parses raw puzzle input text into a structured domain model.
    fn parse(input: &str) -> Result<Self::Input>;

    /// Solves Part 1 using the parsed input.
    fn part1(input: &Self::Input) -> Result<Self::Output1>;

    /// Solves Part 2 using the parsed input.
    fn part2(input: &Self::Input) -> Result<Self::Output2>;
}

/// Execution result of a single puzzle part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartOutcome {
    Solved { answer: String, elapsed: Duration },
    NotImplemented,
    Failed { error: String, elapsed: Duration },
}

impl PartOutcome {
    pub fn elapsed(&self) -> Duration {
        match self {
            Self::Solved { elapsed, .. } | Self::Failed { elapsed, .. } => *elapsed,
            Self::NotImplemented => Duration::ZERO,
        }
    }

    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed { .. })
    }
}

/// Full execution report for running a day (parse + selected parts).
#[derive(Debug, Clone)]
pub struct DayReport {
    pub day: u8,
    pub parse_elapsed: Duration,
    pub part1: Option<PartOutcome>,
    pub part2: Option<PartOutcome>,
}

impl DayReport {
    pub fn total_elapsed(&self) -> Duration {
        let p1 = self
            .part1
            .as_ref()
            .map_or(Duration::ZERO, PartOutcome::elapsed);
        let p2 = self
            .part2
            .as_ref()
            .map_or(Duration::ZERO, PartOutcome::elapsed);
        self.parse_elapsed + p1 + p2
    }

    pub fn has_failure(&self) -> bool {
        self.part1.as_ref().is_some_and(PartOutcome::is_failed)
            || self.part2.as_ref().is_some_and(PartOutcome::is_failed)
    }
}

/// Type-erased, object-safe interface allowing heterogeneous [`Day`] implementations
/// to be stored in a static registry and dispatched uniformly by the runner.
pub trait RunnableDay: Sync {
    fn number(&self) -> u8;
    fn run(&self, raw_input: &str, parts: PartSelection) -> Result<DayReport>;
}

/// Zero-sized adapter bridging a concrete [`Day`] implementation to [`RunnableDay`].
pub struct DayAdapter<T>(PhantomData<fn() -> T>);

impl<T> DayAdapter<T> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> Default for DayAdapter<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn execute_part<O: Display>(f: impl FnOnce() -> Result<O>) -> PartOutcome {
    let start = Instant::now();
    match f() {
        Ok(answer) => PartOutcome::Solved {
            answer: answer.to_string(),
            elapsed: start.elapsed(),
        },
        Err(AocError::NotImplemented) => PartOutcome::NotImplemented,
        Err(err) => PartOutcome::Failed {
            error: err.to_string(),
            elapsed: start.elapsed(),
        },
    }
}

impl<T: Day> RunnableDay for DayAdapter<T> {
    fn number(&self) -> u8 {
        T::NUMBER
    }

    fn run(&self, raw_input: &str, selection: PartSelection) -> Result<DayReport> {
        let parse_start = Instant::now();
        let parsed = T::parse(raw_input)?;
        let parse_elapsed = parse_start.elapsed();

        let part1 = selection
            .includes(Part::One)
            .then(|| execute_part(|| T::part1(&parsed)));
        let part2 = selection
            .includes(Part::Two)
            .then(|| execute_part(|| T::part2(&parsed)));

        Ok(DayReport {
            day: T::NUMBER,
            parse_elapsed,
            part1,
            part2,
        })
    }
}
