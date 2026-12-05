mod cli;

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use clap::{CommandFactory, Parser};

use aoc2026::core::{InputLoader, InputSource, PartSelection, Result, format_duration};
use aoc2026::days;
use aoc2026::scaffold;
use cli::{Cli, Command, RunOptions};

fn main() -> ExitCode {
    let cli = Cli::parse();

    match execute(cli) {
        Ok(had_failure) if had_failure => ExitCode::FAILURE,
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn execute(cli: Cli) -> Result<bool> {
    match cli.command {
        Some(Command::Run { day, opts }) => run_single(day, &opts),
        Some(Command::All { example }) => Ok(run_all(example)),
        Some(Command::New { day, force }) => run_new(day, force).map(|()| false),
        Some(Command::List) => {
            run_list();
            Ok(false)
        }
        None => {
            if let Some(day) = cli.day {
                run_single(day, &cli.run_opts)
            } else {
                Cli::command().print_help()?;
                println!();
                Ok(false)
            }
        }
    }
}

fn run_single(day: u8, opts: &RunOptions) -> Result<bool> {
    let registry = days::registry();
    let loader = InputLoader::default();
    let report = registry.run_day(day, &opts.input_source(), opts.part_selection(), &loader)?;
    print!("{report}");
    Ok(report.has_failure())
}

fn run_all(example: bool) -> bool {
    let registry = days::registry();
    let loader = InputLoader::default();
    let source = if example {
        InputSource::Example
    } else {
        InputSource::Real
    };

    let mut total_elapsed = Duration::ZERO;
    let mut any_failure = false;

    for runnable in registry.all() {
        let day = runnable.number();
        match registry.run_day(day, &source, PartSelection::Both, &loader) {
            Ok(report) => {
                total_elapsed += report.total_elapsed();
                any_failure |= report.has_failure();
                print!("{report}");
            }
            Err(err) => {
                any_failure = true;
                eprintln!("=== Day {day:02} ===\n  ERROR: {err}");
            }
        }
    }

    println!("Total elapsed: {}", format_duration(total_elapsed));
    any_failure
}

fn run_new(day: u8, force: bool) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = scaffold::create_day(root, day, force)?;

    println!("Scaffolded Day {:02}:", report.day);
    println!("  module:  {}", report.module_path.display());
    println!("  input:   {}", report.input_path.display());
    println!("  example: {}", report.example_path.display());
    if report.registered {
        println!("  updated: src/days/mod.rs");
    }
    println!();
    println!("Next steps:");
    println!(
        "  1. Paste your puzzle input into inputs/day{:02}.txt",
        report.day
    );
    println!(
        "  2. Implement parse/part1/part2 and example tests in src/days/day{:02}.rs",
        report.day
    );
    println!("  3. Run tests: cargo test day{:02}", report.day);
    println!("  4. Run input: cargo run --release -- {}", report.day);

    Ok(())
}

fn run_list() {
    let registry = days::registry();
    println!("Registered days:");
    for day in registry.all() {
        println!("  Day {:02}", day.number());
    }
}
