use crate::common::parse::parse_lines;
use crate::core::{AocError, Day, Result};
use std::cmp::Ordering;
use std::collections::HashMap;

pub struct Day01;

type Num = usize;

fn frequency_k(
    input: &Vec<Num>,
    k: usize,
    mut ord: impl FnMut(&usize, &usize) -> Ordering,
) -> Result<Vec<Num>> {
    let mut freq: Vec<_> = input
        .iter()
        .fold(HashMap::<Num, usize>::new(), |mut map, num| {
            *map.entry(*num).or_default() += 1;
            map
        })
        .into_iter()
        .collect();

    freq.sort_by(|a, b| ord(&a.1, &b.1));
    let nums: Vec<_> = freq.iter().rev().map(|(key, _)| *key).take(k).collect();

    if nums.len() < k {
        return Err(AocError::solve("Too few unique values"));
    }
    Ok(nums)
}

impl Day for Day01 {
    const NUMBER: u8 = 1;

    type Input = Vec<Num>;
    type Output1 = Num;
    type Output2 = Num;

    fn parse(input: &str) -> Result<Self::Input> {
        parse_lines(input)
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {
        frequency_k(_input, 3, Num::cmp)?
            .iter()
            .fold(Ok(1), |acc, val| Ok(acc? * val))
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        frequency_k(_input, 3, |a, b| b.cmp(a))?
            .iter()
            .fold(Ok(1), |acc, val| Ok(acc? * val))
    }
}

#[cfg(test)]
mod tests {
    use super::Day01;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_part1::<Day01>(EXAMPLE, 186276);
    }

    #[test]
    fn part2_example() {
        assert_part2::<Day01>(EXAMPLE, 193050);
    }
}
