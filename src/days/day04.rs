use crate::common::parse::parse_lines;
use crate::core::{AocError, Day, Result};
use std::fmt;
use std::str::FromStr;

pub struct Day04;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Color(u8);

impl Color {
    const R: Self = Self(1 << 0);
    const O: Self = Self(1 << 1);
    const Y: Self = Self(1 << 2);
    const G: Self = Self(1 << 3);
    const B: Self = Self(1 << 4);
    const V: Self = Self(1 << 5);
    const ANY: Self = Self(0b0011_1111);

    fn unify(self, other: Self) -> Option<Self> {
        let common = self.0 & other.0;
        (common != 0).then_some(Self(common))
    }
}

impl TryFrom<char> for Color {
    type Error = AocError;

    fn try_from(c: char) -> Result<Self> {
        match c {
            '?' => Ok(Self::ANY),
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            _ => Err(AocError::parse(format!("Cannot parse {:?}", c))),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::R => write!(f, "r"),
            Self::O => write!(f, "o"),
            Self::Y => write!(f, "y"),
            Self::G => write!(f, "g"),
            Self::B => write!(f, "b"),
            Self::V => write!(f, "v"),
            Self::ANY => write!(f, "?"),
            Self(0) => write!(f, "∅"),
            Self(mask) => {
                write!(f, "[")?;
                for (bit, ch) in [
                    (Self::R, 'r'),
                    (Self::O, 'o'),
                    (Self::Y, 'y'),
                    (Self::G, 'g'),
                    (Self::B, 'b'),
                    (Self::V, 'v'),
                ] {
                    if (mask & bit.0) != 0 {
                        write!(f, "{ch}")?;
                    }
                }
                write!(f, "]")
            }
        }
    }
}

impl fmt::Debug for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Instr(Vec<Color>);

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in &self.0 {
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Instr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Instr({self})")
    }
}

impl FromStr for Instr {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Self> {
        let instr = s.chars().map(Color::try_from).collect::<Result<Vec<_>>>()?;
        Ok(Instr(instr))
    }
}

impl From<&[Color]> for Instr {
    fn from(slice: &[Color]) -> Instr {
        Instr(slice.to_vec())
    }
}

impl Instr {
    fn unify(&self, other: &Self) -> Option<Self> {
        let merged = self
            .0
            .iter()
            .zip(&other.0)
            .map(|(&a, &b)| a.unify(b))
            .collect::<Option<Vec<_>>>()?;
        Some(Instr(merged))
    }
}

impl FromIterator<Color> for Instr {
    fn from_iter<T: IntoIterator<Item = Color>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

trait Print {
    fn shortest_seq(instr: &Instr) -> usize;
}

struct BruteF;

impl Print for BruteF {
    fn shortest_seq(instr: &Instr) -> usize {
        'top: for i in 1..instr.0.len() {
            let mut chunks = instr.0.chunks(i);

            let Some(next) = chunks.next() else {
                continue;
            };
            let mut candidate = Instr::from(next);

            for chunk in chunks {
                if let Some(nx) = candidate.unify(&Instr::from(chunk)) {
                    candidate = nx;
                } else {
                    continue 'top;
                }
            }
            return i;
        }
        instr.0.len()
    }
}

impl Day for Day04 {
    const NUMBER: u8 = 4;

    type Input = Vec<Instr>;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input> {
        parse_lines(input)
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {
        Ok(_input.iter().map(|instr| BruteF::shortest_seq(instr)).sum())
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {
        let colors: Vec<_> = _input.iter().flat_map(|instr| instr.0.clone()).collect();
        let main_instr = Instr(colors);
        Ok(BruteF::shortest_seq(&main_instr))
    }
}

#[cfg(test)]
mod tests {
    use super::Day04;
    use crate::core::testing::{assert_part1, assert_part2};

    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_part1::<Day04>("o??v???y", 5);
    }

    #[test]
    fn part1_example_2() {
        assert_part1::<Day04>("??bg?v??", 4);
    }

    #[test]
    fn part1_example_3() {
        assert_part1::<Day04>("??b?????", 1);
    }
    #[test]
    fn part1_example_4() {
        assert_part1::<Day04>("???", 1);
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_part2::<Day04>(EXAMPLE, 0);
    }
}
