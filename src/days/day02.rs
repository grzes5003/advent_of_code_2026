use crate::core::{AocError, Day, Result};
use std::ops::Add;

pub struct Day02;

type Num = usize;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl TryFrom<&char> for Colour {
    type Error = AocError;

    fn try_from(ch: &char) -> Result<Self> {
        match ch {
            'r' => Ok(Colour::R),
            'o' => Ok(Colour::O),
            'y' => Ok(Colour::Y),
            'g' => Ok(Colour::G),
            'b' => Ok(Colour::B),
            'v' => Ok(Colour::V),
            _ => Err(AocError::parse(format!("Invalid colour \"{}\"", ch))),
        }
    }
}

impl Colour {
    fn from_mod(num: usize) -> Self {
        Self::ALL[num % Self::ALL.len()]
    }

    fn distance(self, other: Self) -> u8 {
        if self == other {
            Self::ALL.len() as u8
        } else if (self as u8) > other as u8 {
            other as u8 + Self::ALL.len() as u8 - self as u8
        } else {
            other as u8 - self as u8
        }
    }

    const ALL: [Self; 6] = [Self::R, Self::O, Self::Y, Self::G, Self::B, Self::V];
}

impl Add for Colour {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::ALL[(self as usize + other as usize) % Self::ALL.len()]
    }
}

struct Program {
    instr: Vec<Colour>,
    pos: Colour,
}

impl Program {
    fn execute(self) -> Num {
        self.instr.iter().fold(0, |offset, c| {
            offset + Colour::from_mod(offset).distance(*c) as usize
        })
    }
}

impl Day for Day02 {
    const NUMBER: u8 = 2;

    type Input = Vec<Colour>;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input> {
        input.chars().map(|ch| Colour::try_from(&ch)).collect()
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {
        let program = Program {
            instr: _input.to_owned(),
            pos: Colour::R,
        };
        Ok(program.execute())
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        Err(AocError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::Day02;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "obbvb";

    #[test]
    fn part1_ex1() {
        assert_part1::<Day02>("obbvb", 16);
    }
    #[test]
    fn part1_ex2() {
        assert_part1::<Day02>("roygbv", 11);
    }
    #[test]
    fn part1_ex3() {
        assert_part1::<Day02>("vbgyor", 30);
    }
    #[test]
    fn part1_ex4() {
        assert_part1::<Day02>("vvvvvv", 35);
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_part2::<Day02>(EXAMPLE, 0);
    }
}
