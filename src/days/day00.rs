use crate::common::parse::parse_lines;
use crate::core::{Day, Result};

/// Demonstration day (`Day00`) showing the standard structure of a puzzle solution:
///
/// - `Input`: parsed once and shared by both parts
/// - `Output1` / `Output2`: independent displayable return types (`i64` and `usize`)
/// - `parse`, `part1`, `part2`: pure functions returning `Result`
/// - `tests`: example-based unit tests (inline constant and file-based)
pub struct Day00;

impl Day for Day00 {
    const NUMBER: u8 = 0;

    type Input = Vec<i64>;
    type Output1 = i64;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input> {
        parse_lines(input)
    }

    /// Part 1: sum of all readings.
    fn part1(input: &Self::Input) -> Result<Self::Output1> {
        Ok(input.iter().sum())
    }

    /// Part 2: count how many readings are strictly greater than the previous reading.
    fn part2(input: &Self::Input) -> Result<Self::Output2> {
        let increases = input.windows(2).filter(|pair| pair[1] > pair[0]).count();
        Ok(increases)
    }
}

#[cfg(test)]
mod tests {
    use super::Day00;
    use crate::core::testing::{assert_part1, assert_part2, load_example};

    const EXAMPLE: &str = "\
199
200
208
210
200
207
240
269
260
263
";

    #[test]
    fn part1_inline_example() {
        assert_part1::<Day00>(EXAMPLE, 2256);
    }

    #[test]
    fn part2_inline_example() {
        assert_part2::<Day00>(EXAMPLE, 7);
    }

    #[test]
    fn file_based_example() {
        let example = load_example(0);
        assert_part1::<Day00>(&example, 2256);
        assert_part2::<Day00>(&example, 7);
    }
}
