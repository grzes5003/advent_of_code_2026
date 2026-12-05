use std::fmt::{self, Display};
use std::time::Duration;

use super::day::{DayReport, Part, PartOutcome, PartSelection, RunnableDay};
use super::error::{AocError, Result};
use super::input::{InputLoader, InputSource};

/// Immutable registry of all compiled Advent of Code days.
#[derive(Clone, Copy)]
pub struct Registry {
    days: &'static [&'static dyn RunnableDay],
}

impl Registry {
    pub const fn new(days: &'static [&'static dyn RunnableDay]) -> Self {
        Self { days }
    }

    pub fn all(&self) -> &'static [&'static dyn RunnableDay] {
        self.days
    }

    pub fn get(&self, day: u8) -> Result<&'static dyn RunnableDay> {
        self.days
            .iter()
            .copied()
            .find(|entry| entry.number() == day)
            .ok_or(AocError::UnknownDay(day))
    }

    pub fn run_day(
        &self,
        day: u8,
        source: &InputSource,
        parts: PartSelection,
        loader: &InputLoader,
    ) -> Result<DayReport> {
        let runnable = self.get(day)?;
        let raw_input = loader.load(day, source)?;
        runnable.run(&raw_input, parts)
    }
}

/// Formats a [`Duration`] in human-friendly units (`ns`, `µs`, `ms`, `s`).
pub fn format_duration(duration: Duration) -> String {
    let nanos = duration.as_nanos();
    if nanos < 1_000 {
        format!("{nanos} ns")
    } else if nanos < 1_000_000 {
        format!("{:.2} µs", duration.as_secs_f64() * 1e6)
    } else if nanos < 1_000_000_000 {
        format!("{:.2} ms", duration.as_secs_f64() * 1e3)
    } else {
        format!("{:.3} s", duration.as_secs_f64())
    }
}

impl Display for DayReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "=== Day {:02} (parse: {}, total: {}) ===",
            self.day,
            format_duration(self.parse_elapsed),
            format_duration(self.total_elapsed())
        )?;

        if let Some(outcome) = &self.part1 {
            format_outcome(f, Part::One, outcome)?;
        }
        if let Some(outcome) = &self.part2 {
            format_outcome(f, Part::Two, outcome)?;
        }

        Ok(())
    }
}

fn format_outcome(f: &mut fmt::Formatter<'_>, part: Part, outcome: &PartOutcome) -> fmt::Result {
    match outcome {
        PartOutcome::Solved { answer, elapsed } => {
            if answer.contains('\n') {
                writeln!(f, "  {part} ({}):\n{answer}", format_duration(*elapsed))
            } else {
                writeln!(f, "  {part}: {answer} ({})", format_duration(*elapsed))
            }
        }
        PartOutcome::NotImplemented => writeln!(f, "  {part}: <not implemented>"),
        PartOutcome::Failed { error, elapsed } => {
            writeln!(
                f,
                "  {part}: ERROR: {error} ({})",
                format_duration(*elapsed)
            )
        }
    }
}
