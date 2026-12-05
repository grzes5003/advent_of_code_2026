use crate::core::{AocError, Day, Result};

pub struct Day01;

impl Day for Day01 {
    const NUMBER: u8 = 1;

    type Input = Vec<String>;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input> {
        Ok(input.lines().map(str::to_owned).collect())
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {
        Err(AocError::NotImplemented)
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        Err(AocError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::Day01;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "\
";

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part1_example() {
        assert_part1::<Day01>(EXAMPLE, 0);
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_part2::<Day01>(EXAMPLE, 0);
    }
}
