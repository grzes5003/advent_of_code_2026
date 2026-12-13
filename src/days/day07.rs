use std::collections::HashMap;
use std::ops::{Add, Mul, Neg};
use std::str::FromStr;

use crate::common::parse::split_once_trimmed;
use crate::core::{AocError, Day, Result};

pub struct Day07;

type Num = isize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    Shovel,
    Name(String),
}

impl From<&str> for Token {
    fn from(s: &str) -> Self {
        if s == "SHOVEL" {
            Self::Shovel
        } else {
            Self::Name(s.to_owned())
        }
    }
}

impl FromStr for Token {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.trim();
        if s == "SHOVEL" {
            return Ok(Self::Shovel);
        }
        if !s.is_empty() && s.bytes().all(|b| b.is_ascii_uppercase()) {
            Ok(Self::Name(s.to_owned()))
        } else {
            Err(AocError::parse(format!("invalid token '{s}'")))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos(pub Num, pub Num);

impl Pos {
    fn avg(a: Self, b: Self) -> Self {
        let new = a + b;
        Pos(new.0 / 2, new.1 / 2)
    }
}

impl Add for Pos {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }
}

impl Neg for Pos {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0, -self.1)
    }
}

impl Mul<Num> for Pos {
    type Output = Self;

    fn mul(self, n: Num) -> Self {
        Pos(self.0 * n, self.1 * n)
    }
}

impl FromStr for Pos {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Self> {
        let (x, y) = split_once_trimmed(s, ",")?;
        let x = x
            .parse::<Num>()
            .map_err(|err| AocError::parse(format!("invalid x '{x}': {err}")))?;
        let y = y
            .parse::<Num>()
            .map_err(|err| AocError::parse(format!("invalid y '{y}': {err}")))?;
        Ok(Self(x, y))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Eq(Pos),
    From(Token, Pos),
    Between(Token, Token),
    RBetween(Token, Token),
}

impl FromStr for Op {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Self> {
        let words: Vec<&str> = s.split_whitespace().collect();
        match words.as_slice() {
            ["at", coords] => Ok(Self::Eq(coords.parse()?)),
            [delta, "from", tok] => Ok(Self::From(tok.parse()?, delta.parse()?)),
            ["between", a, "and", b] => Ok(Self::Between(a.parse()?, b.parse()?)),
            _ => Err(AocError::parse(format!("cannot parse op '{s}'"))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Eval {
    pub dict: HashMap<Token, Op>,
}

impl Eval {
    fn _from_line(line: &str) -> Result<(Token, Op)> {
        let (lhs, rhs) = split_once_trimmed(line, " is ")?;
        Ok((lhs.parse()?, rhs.parse()?))
    }

    fn eval(&self, token: &Token) -> Pos {
        let op = self
            .dict
            .get(token)
            .expect(format!("Token not found for some reason '{:?}'", token).as_str());
        match op {
            Op::Eq(val) => *val,
            Op::From(tkn, delta) => self.eval(tkn) + *delta,
            Op::Between(a, b) => {
                let a_pos = self.eval(a);
                let b_pos = self.eval(b);
                Pos::avg(a_pos, b_pos)
            }
            Op::RBetween(a, b) => {
                let a_pos = self.eval(a);
                let b_pos = -self.eval(b);
                (a_pos * 2) + b_pos
            }
        }
    }

    // return new Self with expanded dict.
    fn new_exanded(&self) -> Self {
        let mut new_dict = HashMap::new();
        let mut known: HashMap<&Token, Pos> = self
            .dict
            .iter()
            .filter_map(|(tok, op)| match op {
                Op::Eq(pos) => Some((tok, *pos)),
                _ => None,
            })
            .collect();
        for (tkn, op) in self.dict.iter() {
            new_dict.insert(tkn.clone(), op.clone());
            match op {
                Op::From(t, delta) => {
                    new_dict.insert(t.clone(), Op::From(tkn.clone(), -*delta));
                }
                Op::Between(a, b) => {
                    new_dict.insert(a.clone(), Op::RBetween(tkn.clone(), b.clone()));
                    new_dict.insert(b.clone(), Op::RBetween(tkn.clone(), a.clone()));
                }
                _ => (),
            }
        }
        Self { dict: new_dict }
    }
}

impl FromStr for Eval {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Self> {
        let dict = s
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(idx, line)| {
                Self::_from_line(line)
                    .map_err(|err| AocError::parse(format!("line {}: {err}", idx + 1)))
            })
            .collect::<Result<HashMap<_, _>>>()?;

        Ok(Self { dict })
    }
}

impl Day for Day07 {
    const NUMBER: u8 = 7;

    type Input = Eval;
    type Output1 = String;
    type Output2 = String;

    fn parse(input: &str) -> Result<Self::Input> {
        input.parse()
    }

    fn part1(input: &Self::Input) -> Result<Self::Output1> {
        let res = input.eval(&Token::Shovel);
        Ok(format!("{},{}", res.0, res.1))
    }

    fn part2(input: &Self::Input) -> Result<Self::Output2> {
        let res = input.new_exanded().eval(&Token::from("X"));
        Ok(format!("{},{}", res.0, res.1))
    }
}

#[cfg(test)]
mod tests {
    use super::{Day07, Op, Pos, Token};
    use crate::core::Day;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn parses_ops() {
        let eval = Day07::parse(EXAMPLE).unwrap();
        assert_eq!(eval.dict.len(), 8);
        assert_eq!(
            eval.dict.get(&Token::from("A")),
            Some(&Op::Eq(Pos(10_606, 13_707)))
        );
        assert_eq!(
            eval.dict.get(&Token::from("B")),
            Some(&Op::From(Token::from("A"), Pos(17, -161)))
        );
        assert_eq!(
            eval.dict.get(&Token::from("G")),
            Some(&Op::From(Token::from("H"), Pos(0, 0)))
        );
        assert_eq!(
            eval.dict.get(&Token::Shovel),
            Some(&Op::Between(Token::from("F"), Token::from("C")))
        );
        assert_eq!(
            eval.dict.get(&Token::from("D")),
            Some(&Op::Between(Token::from("E"), Token::from("B")))
        );
    }

    #[test]
    fn part1_example() {
        assert_part1::<Day07>(EXAMPLE, "10185,13797".to_string());
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_part2::<Day07>(EXAMPLE, 0);
    }
}
