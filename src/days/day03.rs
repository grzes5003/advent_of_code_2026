use crate::core::{AocError, Day, Result};
use std::collections::HashSet;

pub struct Day03;

#[derive(Hash, Eq, PartialEq, Debug, Ord, PartialOrd, Clone)]
struct Point(usize, usize);

pub struct Map {
    points_hm: HashSet<Point>,
    points_v: Vec<Point>,
}

impl From<&str> for Map {
    fn from(input: &str) -> Map {
        let mut points = HashSet::<Point>::new();
        for (y, line) in input
            .lines()
            .filter(|line| !line.trim().is_empty())
            .enumerate()
        {
            for (x, ch) in line.chars().enumerate() {
                if ch == '#' {
                    points.insert(Point(x, y));
                }
            }
        }

        let mut sorted_points: Vec<Point> = points.iter().map(|p| p.clone()).collect();
        sorted_points.sort_by(|a, b| match a.1.cmp(&b.1) {
            std::cmp::Ordering::Equal => a.0.cmp(&b.0),
            x => x,
        });

        Map {
            points_hm: points,
            points_v: sorted_points,
        }
    }
}

impl Map {
    fn is_rect(&self, a: &Point, b: &Point) -> bool {
        if a.1 == b.1 {
            let edge = b.0 - a.0;
            if self.points_hm.contains(&Point(a.0, a.1 + edge))
                && self.points_hm.contains(&Point(b.0, b.1 + edge))
            {
                return true;
            }
        } else {
            assert!(a.0 == b.0); // Must be x aligned
            let edge = b.1 - a.1;
            if self.points_hm.contains(&Point(a.0 + edge, a.1))
                && self.points_hm.contains(&Point(b.0 + edge, b.1))
            {
                return true;
            }
        }
        false
    }

    fn search_rect(&self) -> usize {
        let mut counter = 0;
        for (i, a) in self.points_v.iter().enumerate() {
            for b in self.points_v.iter().skip(i + 1) {
                if a.1 != b.1 {
                    break;
                }
                if self.is_rect(a, b) {
                    counter += 1;
                }
            }
        }
        counter
    }
}

impl Day for Day03 {
    const NUMBER: u8 = 3;

    type Input = Map;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input> {
        Ok(Map::from(input))
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {
        Ok(_input.search_rect())
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        Err(AocError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::Day03;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "\
.##..
.##.#
.....
#.##.
..##.
";

    #[test]
    fn part1_example() {
        assert_part1::<Day03>(EXAMPLE, 2);
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_part2::<Day03>(EXAMPLE, 0);
    }
}
