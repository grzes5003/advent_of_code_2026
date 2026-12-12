use itertools::Itertools;

use crate::core::{AocError, Day, Result};
use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;
use std::vec;

pub struct Day06;

type Id = usize;
type Xy = (Id, Id);

pub struct Grid {
    map: HashMap<Id, Vec<Id>>,
    cartesian: Option<HashMap<Xy, Id>>,
}

fn parse_line(s: &str) -> Result<(Id, Vec<Id>)> {
    if let Some((key, vals)) = s.split_once("-") {
        let key = key
            .parse::<Id>()
            .or(Err(AocError::parse("Cant parse key")))?;
        let vals = vals
            .split(',')
            .map(|val| val.parse::<Id>())
            .collect::<Result<Vec<_>, _>>()
            .or(Err(AocError::parse("cant parse")))?;
        return Ok((key, vals));
    }

    Err(AocError::parse("Cant parse str"))
}

impl FromStr for Grid {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self> {
        let items: Vec<_> = s
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| parse_line(line.trim()))
            .collect::<Result<_>>()?;
        Ok(Self {
            map: items
                .into_iter()
                .fold(HashMap::new(), |mut map, (key, vals)| {
                    map.insert(key, vals);
                    map
                }),
            cartesian: None,
        })
    }
}

impl Grid {
    fn populate(&mut self) {
        for (key, vals) in self.map.clone().into_iter() {
            for val in vals.iter() {
                self.map
                    .entry(*val)
                    .and_modify(|vec| vec.push(key))
                    .or_insert(vec![key]);
            }
        }
    }

    fn _candidates(&self, start: Id) {
        let mut seen = HashSet::<Id>::from_iter(vec![start]);
        let mut queue = VecDeque::from(vec![start]);

        let mut depht = 0;
        while let Some(id) = queue.pop_front() {
            ();

            for next_id in self.map.get(&id).unwrap() {
                if seen.insert(*next_id) {
                    queue.push_back(*next_id);
                }
            }
        }
    }

    fn distance(&self, src: Id, dest: Id) -> usize {
        let mut seen = HashSet::<Id>::from_iter(vec![src]);
        let mut queue = VecDeque::from(vec![(src, 0)]);

        while let Some((id, depth)) = queue.pop_front() {
            if id == dest {
                return depth;
            }
            for next_id in self.map.get(&id).unwrap() {
                if seen.insert(*next_id) {
                    queue.push_back((*next_id, depth + 1));
                }
            }
        }
        panic!("Didn't find distance for some reason");
    }

    fn transform(&mut self) {
        let corner = self.find_corners().first().unwrap();
    }

    // Well, there turns out grid is always a square
    fn find_corners(&self) -> Vec<Id> {
        self.map
            .iter()
            .filter(|(_, vals)| vals.len() == 2)
            .map(|(key, _)| *key)
            .collect()
    }

    fn diagonal_middle(&self, a: Id, b: Id) -> Vec<Id> {
        let get = |key| self.map.get(&key).unwrap();

        let mut seen_a = HashSet::<Id>::from_iter(vec![a]);
        let mut seen_b = HashSet::<Id>::from_iter(vec![b]);
        let mut queue_a = VecDeque::from(vec![a]);
        let mut queue_b = VecDeque::from(vec![b]);

        while let (Some(a), Some(b)) = (queue_a.pop_front(), queue_b.pop_front()) {
            if seen_a.contains(&b) || seen_b.contains(&a) {
                queue_a.push_back(a);
                return queue_a.into();
            }

            for next_a in get(a) {
                if seen_a.contains(next_a) {
                    continue;
                }
                seen_a.insert(*next_a);
                queue_a.push_back(*next_a);
            }

            for next_b in get(b) {
                if seen_b.contains(next_b) {
                    continue;
                }
                seen_b.insert(*next_b);
                queue_b.push_back(*next_b);
            }
        }

        panic!("Wtf")
    }
}

impl Day for Day06 {
    const NUMBER: u8 = 6;

    type Input = Grid;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input> {
        let mut grid = Grid::from_str(input)?;
        grid.populate();
        Ok(grid)
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {
        let mut corners = _input.find_corners();
        if corners.len() != 4 {
            return Err(AocError::solve("wtf"));
        }

        let first = corners[0];
        corners[1..].sort_by_key(|&c| _input.distance(first, c));
        let pairs = [(corners[0], corners[3]), (corners[1], corners[2])];

        let mut candidates = HashSet::new();
        for (a, b) in pairs {
            let result = _input.diagonal_middle(a, b);
            for item in result {
                if !candidates.insert(item) {
                    return Ok(item);
                }
            }
        }

        let result = candidates
            .into_iter()
            .filter(|id| _input.map.get(id).unwrap().len() == 4)
            .next();
        Ok(result.unwrap())
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        Err(AocError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::Day06;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        assert_part1::<Day06>(EXAMPLE, 6);
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_part2::<Day06>(EXAMPLE, 0);
    }
}
