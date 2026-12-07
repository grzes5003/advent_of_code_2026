use crate::core::{Day, Result};
use std::collections::{HashMap, HashSet};

pub struct Day03;

#[derive(Hash, Eq, PartialEq, Debug, Ord, PartialOrd, Clone)]
struct Point(usize, usize);

pub struct Map {
    points_hm: HashSet<Point>,
    points_v: Vec<Point>,
}

impl Point {
    fn taxi_dist(&self, other: &Point) -> usize {
        (self.0 as isize - other.0 as isize).abs() as usize
            + (self.1 as isize - other.1 as isize).abs() as usize
    }

    fn middle(&self, other: &Point) -> Point {
        let div = |a, b| {
            let (_a, _b) = (a as f32, b as f32);
            ((std::cmp::min(a, b) as f32 + ((_a - _b).abs() / 2.0)) * 2.0) as usize
        };
        let x = div(self.0, other.0);
        let y = div(self.1, other.1);

        Point(x, y)
    }

    fn is_rect((a, b): &(&Point, &Point), (c, d): &(&Point, &Point)) -> bool {
        if a.taxi_dist(c) == b.taxi_dist(d)
            && b.taxi_dist(d) == b.taxi_dist(c)
            && c.taxi_dist(d) == a.taxi_dist(b)
        {
            return true;
        }
        false
    }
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
    fn is_aligned_rect(&self, a: &Point, b: &Point) -> bool {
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

    fn search_aligned_rect(&self) -> usize {
        let mut counter = 0;
        for (i, a) in self.points_v.iter().enumerate() {
            for b in self.points_v.iter().skip(i + 1) {
                if a.1 != b.1 {
                    break;
                }
                if self.is_aligned_rect(a, b) {
                    counter += 1;
                }
            }
        }
        counter
    }

    fn search_rect_all(&self) -> usize {
        let mut counter = 0;
        let mut candidates = HashMap::<Point, Vec<(&Point, &Point)>>::new();

        for (i, a) in self.points_v.iter().enumerate() {
            for b in self.points_v.iter().skip(i + 1) {
                let middle = a.middle(b);
                candidates.entry(middle).or_default().push((a, b));
            }
        }

        // Trim lengts with no potential
        candidates = candidates
            .into_iter()
            .filter(|(_, v)| v.len() >= 2)
            .collect();

        for l in candidates.values() {
            let dist_hm = l.iter().fold(
                HashMap::<usize, Vec<(&Point, &Point)>>::new(),
                |mut dist, (a, b)| {
                    dist.entry(a.taxi_dist(b)).or_default().push((a, b));
                    dist
                },
            );
            let v: Vec<&Vec<_>> = dist_hm.values().collect();
            for group in v.iter() {
                for (i, a) in group.iter().enumerate() {
                    for b in group.iter().skip(i + 1) {
                        if Point::is_rect(&a, &b) {
                            counter += 1;
                        }
                    }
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
        Ok(_input.search_aligned_rect())
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        Ok(_input.search_rect_all())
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

    const EXAMPLE_2: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    #[test]
    fn part2_example() {
        assert_part2::<Day03>(EXAMPLE_2, 5);
    }

    const EXAMPLE_3: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

    #[test]
    fn part2_example_2() {
        assert_part2::<Day03>(EXAMPLE_3, 6);
    }

    const EXAMPLE_4: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    #[test]
    fn part2_example_3() {
        assert_part2::<Day03>(EXAMPLE_4, 6);
    }

    const EXAMPLE_5: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn part2_example_4() {
        assert_part2::<Day03>(EXAMPLE_5, 196);
    }

    const EXAMPLE_6: &str = "\
##..
.##.
";

    #[test]
    fn part2_example_5() {
        assert_part2::<Day03>(EXAMPLE_6, 0);
    }
}
