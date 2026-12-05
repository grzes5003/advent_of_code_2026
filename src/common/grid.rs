use std::fmt::{self, Display};
use std::ops::{Add, Sub};

use crate::core::{AocError, Result};

/// Signed 2D grid coordinate `(row, col)` with `(0, 0)` at the top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Pos {
    pub row: isize,
    pub col: isize,
}

impl Pos {
    pub const fn new(row: isize, col: isize) -> Self {
        Self { row, col }
    }

    #[must_use]
    pub const fn step(self, dir: Dir4) -> Self {
        let (dr, dc) = dir.delta();
        Self {
            row: self.row + dr,
            col: self.col + dc,
        }
    }

    #[must_use]
    pub const fn step8(self, dir: Dir8) -> Self {
        let (dr, dc) = dir.delta();
        Self {
            row: self.row + dr,
            col: self.col + dc,
        }
    }

    pub const fn manhattan_distance(self, other: Self) -> usize {
        self.row.abs_diff(other.row) + self.col.abs_diff(other.col)
    }

    pub fn neighbors4(self) -> impl Iterator<Item = Self> {
        Dir4::ALL.into_iter().map(move |dir| self.step(dir))
    }

    pub fn neighbors8(self) -> impl Iterator<Item = Self> {
        Dir8::ALL.into_iter().map(move |dir| self.step8(dir))
    }
}

impl Add for Pos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            row: self.row + rhs.row,
            col: self.col + rhs.col,
        }
    }
}

impl Sub for Pos {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            row: self.row - rhs.row,
            col: self.col - rhs.col,
        }
    }
}

/// 4-way cardinal directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir4 {
    North,
    East,
    South,
    West,
}

impl Dir4 {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub const fn delta(self) -> (isize, isize) {
        match self {
            Self::North => (-1, 0),
            Self::East => (0, 1),
            Self::South => (1, 0),
            Self::West => (0, -1),
        }
    }

    #[must_use]
    pub const fn turn_right(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    #[must_use]
    pub const fn turn_left(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }
}

/// 8-way compass directions (cardinal + diagonal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir8 {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Dir8 {
    pub const ALL: [Self; 8] = [
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
    ];

    pub const fn delta(self) -> (isize, isize) {
        match self {
            Self::North => (-1, 0),
            Self::NorthEast => (-1, 1),
            Self::East => (0, 1),
            Self::SouthEast => (1, 1),
            Self::South => (1, 0),
            Self::SouthWest => (1, -1),
            Self::West => (0, -1),
            Self::NorthWest => (-1, -1),
        }
    }
}

/// Cache-friendly rectangular 2D grid backed by a contiguous `Vec<T>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl Grid<char> {
    /// Parses a rectangular grid of characters from multiline text.
    pub fn from_char_str(input: &str) -> Result<Self> {
        Self::from_str_mapped(input, Ok)
    }
}

impl<T> Grid<T> {
    /// Creates a `width x height` grid filled with clones of `value`.
    pub fn new_filled(width: usize, height: usize, value: T) -> Self
    where
        T: Clone,
    {
        Self {
            width,
            height,
            cells: vec![value; width * height],
        }
    }

    /// Parses a rectangular grid from multiline text by mapping each character with `f`.
    pub fn from_str_mapped<F>(input: &str, mut f: F) -> Result<Self>
    where
        F: FnMut(char) -> Result<T>,
    {
        let lines: Vec<&str> = input.lines().filter(|line| !line.is_empty()).collect();

        let height = lines.len();
        if height == 0 {
            return Err(AocError::parse("cannot parse empty input into Grid"));
        }

        let width = lines[0].chars().count();
        let mut cells = Vec::with_capacity(width * height);

        for (row_idx, line) in lines.iter().enumerate() {
            let mut row_len = 0;
            for ch in line.chars() {
                cells.push(f(ch)?);
                row_len += 1;
            }
            if row_len != width {
                return Err(AocError::parse(format!(
                    "ragged grid at row {}: expected width {width}, got {row_len}",
                    row_idx + 1
                )));
            }
        }

        Ok(Self {
            width,
            height,
            cells,
        })
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }

    pub fn in_bounds(&self, pos: Pos) -> bool {
        pos.row >= 0
            && pos.col >= 0
            && (pos.row as usize) < self.height
            && (pos.col as usize) < self.width
    }

    fn index_of(&self, pos: Pos) -> Option<usize> {
        self.in_bounds(pos)
            .then(|| (pos.row as usize) * self.width + (pos.col as usize))
    }

    pub fn get(&self, pos: Pos) -> Option<&T> {
        self.index_of(pos).map(|idx| &self.cells[idx])
    }

    pub fn get_mut(&mut self, pos: Pos) -> Option<&mut T> {
        self.index_of(pos).map(|idx| &mut self.cells[idx])
    }

    pub fn set(&mut self, pos: Pos, value: T) -> bool {
        if let Some(cell) = self.get_mut(pos) {
            *cell = value;
            true
        } else {
            false
        }
    }

    pub fn iter_coords(&self) -> impl Iterator<Item = (Pos, &T)> {
        self.cells.iter().enumerate().map(|(idx, cell)| {
            let row = (idx / self.width) as isize;
            let col = (idx % self.width) as isize;
            (Pos::new(row, col), cell)
        })
    }

    pub fn find(&self, target: &T) -> Option<Pos>
    where
        T: PartialEq,
    {
        self.iter_coords()
            .find_map(|(pos, cell)| (cell == target).then_some(pos))
    }

    pub fn find_all(&self, target: &T) -> Vec<Pos>
    where
        T: PartialEq,
    {
        self.iter_coords()
            .filter_map(|(pos, cell)| (cell == target).then_some(pos))
            .collect()
    }

    pub fn neighbors4(&self, pos: Pos) -> impl Iterator<Item = (Pos, &T)> {
        pos.neighbors4()
            .filter_map(|next| self.get(next).map(|cell| (next, cell)))
    }

    pub fn neighbors8(&self, pos: Pos) -> impl Iterator<Item = (Pos, &T)> {
        pos.neighbors8()
            .filter_map(|next| self.get(next).map(|cell| (next, cell)))
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.height {
            if row > 0 {
                writeln!(f)?;
            }
            let start = row * self.width;
            for cell in &self.cells[start..start + self.width] {
                write!(f, "{cell}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_grid_and_queries_neighbors() {
        let grid = Grid::from_char_str("S..\n.#.\n..E\n").unwrap();
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 3);
        assert_eq!(grid.find(&'S'), Some(Pos::new(0, 0)));
        assert_eq!(grid.find(&'E'), Some(Pos::new(2, 2)));

        let corner_neighbors: Vec<Pos> = grid.neighbors4(Pos::new(0, 0)).map(|(p, _)| p).collect();
        assert_eq!(corner_neighbors, vec![Pos::new(0, 1), Pos::new(1, 0)]);

        let center_neighbors8: usize = grid.neighbors8(Pos::new(1, 1)).count();
        assert_eq!(center_neighbors8, 8);
    }

    #[test]
    fn rejects_ragged_grid() {
        assert!(Grid::from_char_str("abc\nde\n").is_err());
    }

    #[test]
    fn dir4_turns_are_consistent() {
        assert_eq!(Dir4::North.turn_right(), Dir4::East);
        assert_eq!(Dir4::North.turn_left(), Dir4::West);
        assert_eq!(Dir4::East.opposite(), Dir4::West);
    }
}
