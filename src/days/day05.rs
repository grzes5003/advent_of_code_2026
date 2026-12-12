use itertools::Itertools;

use crate::core::{AocError, Day, Result};
use std::collections::{HashSet, VecDeque};
use std::ops::Add;
use std::str::FromStr;

pub struct Day05;

type Num = u64;

const LIMIT: Num = 9999;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Op {
    App(Num),
    Mult(Num),
    Div(Num),
    Replace(Num, Num),
    Oct,
    Bksp,
}

impl Add<&Op> for Num {
    type Output = Self;

    fn add(self, other: &Op) -> Self {
        let res = match other {
            &Op::App(n) => self * 10 + n,
            &Op::Mult(n) => self * n,
            &Op::Div(n) => self / n,
            &Op::Replace(a, b) => self
                .to_string()
                .replace(a.to_string().as_str(), b.to_string().as_str())
                .parse::<Num>()
                .unwrap(),
            &Op::Oct => format!("{self:o}").parse::<Num>().unwrap(),
            &Op::Bksp => self / 10,
        };
        if res <= LIMIT { res } else { self }
    }
}

impl Op {
    fn is_legal(num: Num, op: &Op) -> bool {
        let new_num = num + op;
        new_num != num
    }
}

impl FromStr for Op {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Self> {
        let err = || AocError::parse(format!("Malformed token {:?}", s));

        let mut chars = s.chars();
        if chars.next() != Some('[') {
            return Err(err());
        }
        let body: String = chars.take_while_ref(|c| *c != ']').collect();
        if chars.next() != Some(']') || chars.next() != None {
            return Err(err());
        }

        if body == "oct" {
            return Ok(Op::Oct);
        }

        if body == "bksp" {
            return Ok(Op::Bksp);
        }

        if let Some((a, b)) = body.split_once("->") {
            let a_num = a.parse::<Num>().or(Err(err()))?;
            let b_num = b.parse::<Num>().or(Err(err()))?;
            return Ok(Op::Replace(a_num, b_num));
        }

        match body.chars().next() {
            Some('*') => Ok(Op::Mult(
                body.strip_prefix("*")
                    .unwrap()
                    .parse::<Num>()
                    .or(Err(err()))?,
            )),
            Some('/') => Ok(Op::Div(
                body.strip_prefix("/")
                    .unwrap()
                    .parse::<Num>()
                    .or(Err(err()))?,
            )),
            _ => Ok(Op::App(body.parse::<Num>().or(Err(AocError::parse("s")))?)),
        }
    }
}

fn exprole_all_ops(ops: &Vec<Op>) -> HashSet<Num> {
    let mut sums = HashSet::<Num>::new();

    let mut queue: VecDeque<(Num, _)> = ops.iter().map(|op| (0, op)).collect();
    while let Some((prev_sum, curr_op)) = queue.pop_front() {
        let curr_sum = prev_sum + curr_op;
        if !sums.insert(curr_sum) {
            continue;
        }

        for next_op in ops.iter() {
            if Op::is_legal(curr_sum, next_op) {
                queue.push_back((curr_sum, next_op));
            }
        }
    }
    sums
}

fn sequences_up_to(items: &'_ Vec<Op>, limit: usize) -> impl Iterator<Item = Vec<&'_ Op>> + '_ {
    std::iter::once(Vec::new()).chain(
        (1..=limit).flat_map(move |len| {
            std::iter::repeat_n(items.into_iter(), len).multi_cartesian_product()
        }),
    )
}

fn fold_ops(items: &Vec<&Op>) -> Num {
    items.iter().fold(0, |acc, op| acc + *op)
}

fn explore_ops_limit(items: &Vec<Op>, depth: usize) -> Num {
    sequences_up_to(items, depth)
        .fold(HashSet::<Num>::new(), |mut set, vec| {
            set.insert(fold_ops(&vec));
            set
        })
        .into_iter()
        .sum()
}

impl Day for Day05 {
    const NUMBER: u8 = 5;

    type Input = Vec<Op>;
    type Output1 = Num;
    type Output2 = Num;

    fn parse(input: &str) -> Result<Self::Input> {
        input
            .trim_ascii()
            .split_whitespace()
            .map(|token| Op::from_str(token))
            .collect()
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {
        Ok(explore_ops_limit(_input, 3))
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        Ok(exprole_all_ops(_input).into_iter().sum())
    }
}

#[cfg(test)]
mod tests {
    use super::Day05;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_part1::<Day05>(EXAMPLE, 4268);
    }

    #[test]
    fn part2_example() {
        assert_part2::<Day05>(EXAMPLE, 35332647);
    }
}
