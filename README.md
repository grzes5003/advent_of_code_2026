# Advent of Code 2026 (Rust Template)

A modern Rust (2024 edition) template for solving Advent of Code puzzles with a clean separation between the **abstraction layer**, **common utilities**, and **per-day solutions**.

Inputs are never fetched automatically — paste your puzzle inputs into `inputs/dayXX.txt` by hand.

## Architecture

```text
src/
├── core/        # Abstraction layer: Day trait, RunnableDay, InputLoader, Registry, testing helpers
├── common/      # Reusable AoC utilities: parsing, 2D Grid/Pos/Dir, math helpers
├── days/        # Puzzle solutions (day00.rs demo + register_days! macro in mod.rs)
├── scaffold.rs  # Generator for `cargo run -- new <day>`
├── cli.rs       # CLI argument definitions
├── lib.rs       # Library root
└── main.rs      # Thin binary entry point
```

## Quick Start

### 1. Run the included `Day00` demonstration

```powershell
# Run Day00 unit tests (inline + file-based example inputs)
cargo test day00

# Run Day00 against inputs/day00.txt
cargo run -- 0

# Run Day00 against inputs/examples/day00.txt
cargo run -- 0 --example

# Run only Part 1
cargo run -- 0 --part 1
```

### 2. Add a new day

```powershell
cargo run -- new 1
```

This creates:
- `src/days/day01.rs` — ready-to-fill `Day` implementation and example test stubs
- `inputs/day01.txt` — empty placeholder for your personal puzzle input (gitignored)
- `inputs/examples/day01.txt` — empty placeholder for optional file-based example input
- Registers `day01 => Day01` automatically in `src/days/mod.rs`

### 3. Solve, test, and run

```powershell
# Test a single day using its example inputs
cargo test day01

# Run a day on your pasted real input (release mode for accurate timings)
cargo run --release -- 1

# Run a single part or custom input file
cargo run -- 1 --part 1
cargo run -- 1 --input path/to/custom.txt

# Run all registered days with a timing summary
cargo run --release -- all

# List registered days
cargo run -- list
```
