use std::path::PathBuf;

use thiserror::Error;

/// Convenience result alias used throughout the crate.
pub type Result<T, E = AocError> = std::result::Result<T, E>;

/// Unified error type for puzzle parsing, solving, input loading, and CLI operations.
#[derive(Debug, Error)]
pub enum AocError {
    #[error("not yet implemented")]
    NotImplemented,

    #[error("day {0:02} is not registered (run `cargo run -- list` to see available days)")]
    UnknownDay(u8),

    #[error("invalid day {0}: expected a value in 0..=25")]
    InvalidDay(u8),

    #[error(
        "input file not found at '{}'. Paste your Day {day:02} input there and re-run.",
        path.display()
    )]
    MissingInput { path: PathBuf, day: u8 },

    #[error(
        "input file at '{}' is empty. Paste your Day {day:02} input there and re-run.",
        path.display()
    )]
    EmptyInput { path: PathBuf, day: u8 },

    #[error("parse error: {0}")]
    Parse(String),

    #[error("solution error: {0}")]
    Solve(String),

    #[error("scaffold error: {0}")]
    Scaffold(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl AocError {
    pub fn parse(msg: impl Into<String>) -> Self {
        Self::Parse(msg.into())
    }

    pub fn solve(msg: impl Into<String>) -> Self {
        Self::Solve(msg.into())
    }

    pub fn scaffold(msg: impl Into<String>) -> Self {
        Self::Scaffold(msg.into())
    }
}
