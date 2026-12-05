use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use aoc2026::core::{InputSource, Part, PartSelection};

#[derive(Debug, Parser)]
#[command(
    name = "aoc2026",
    about = "Advent of Code 2026 runner and day scaffolder",
    args_conflicts_with_subcommands = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Day number to run (shorthand for `run <DAY>`)
    #[arg(value_name = "DAY")]
    pub day: Option<u8>,

    #[command(flatten)]
    pub run_opts: RunOptions,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run a single day's solution
    Run {
        /// Day number (e.g. 0 for demo, 1..=25 for Advent of Code days)
        day: u8,

        #[command(flatten)]
        opts: RunOptions,
    },
    /// Run all registered days and print a timing summary
    All {
        /// Use `inputs/examples/dayXX.txt` instead of `inputs/dayXX.txt`
        #[arg(short, long)]
        example: bool,
    },
    /// Scaffold a new day module, input placeholders, and registration
    New {
        /// Day number to generate (1..=25)
        day: u8,

        /// Overwrite an existing `src/days/dayXX.rs` file
        #[arg(short, long)]
        force: bool,
    },
    /// List all currently registered days
    List,
}

#[derive(Debug, Clone, Args, Default)]
pub struct RunOptions {
    /// Run only Part 1 or Part 2
    #[arg(short, long, value_enum)]
    pub part: Option<CliPart>,

    /// Load `inputs/examples/dayXX.txt` instead of `inputs/dayXX.txt`
    #[arg(short, long, conflicts_with = "input")]
    pub example: bool,

    /// Load puzzle input from a custom file path
    #[arg(short, long, value_name = "PATH", conflicts_with = "example")]
    pub input: Option<PathBuf>,
}

impl RunOptions {
    pub fn part_selection(&self) -> PartSelection {
        match self.part {
            None => PartSelection::Both,
            Some(CliPart::One) => PartSelection::Only(Part::One),
            Some(CliPart::Two) => PartSelection::Only(Part::Two),
        }
    }

    pub fn input_source(&self) -> InputSource {
        if let Some(path) = &self.input {
            InputSource::Custom(path.clone())
        } else if self.example {
            InputSource::Example
        } else {
            InputSource::Real
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CliPart {
    #[value(name = "1")]
    One,
    #[value(name = "2")]
    Two,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shorthand_day_and_options() {
        let cli = Cli::try_parse_from(["aoc2026", "0", "--part", "1", "--example"]).unwrap();
        assert!(cli.command.is_none());
        assert_eq!(cli.day, Some(0));
        assert_eq!(
            cli.run_opts.part_selection(),
            PartSelection::Only(Part::One)
        );
        assert_eq!(cli.run_opts.input_source(), InputSource::Example);
    }

    #[test]
    fn parses_subcommands() {
        let cli = Cli::try_parse_from(["aoc2026", "new", "5"]).unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::New {
                day: 5,
                force: false
            })
        ));

        let cli = Cli::try_parse_from(["aoc2026", "all", "--example"]).unwrap();
        assert!(matches!(cli.command, Some(Command::All { example: true })));
    }
}
