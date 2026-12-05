pub mod day;
pub mod error;
pub mod input;
pub mod runner;
pub mod testing;

pub use day::{Day, DayAdapter, DayReport, Part, PartOutcome, PartSelection, RunnableDay};
pub use error::{AocError, Result};
pub use input::{InputLoader, InputSource};
pub use runner::{Registry, format_duration};
