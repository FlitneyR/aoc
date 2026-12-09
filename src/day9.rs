use std::fmt::Display;
use std::str::FromStr;
use anyhow::anyhow;
use crate::common::{Array2D, Vector};
use crate::declare_day;

declare_day!(9);

#[derive(Debug, PartialEq, Clone, Copy)]
enum SuperPosition<DefiniteType, UncertainType> {
    Defined(DefiniteType),
    Uncertain(UncertainType),
}

impl<DefiniteType, UncertainType> SuperPosition<DefiniteType, UncertainType> {
    fn is_definite(&self) -> bool {
        match self {
            SuperPosition::Defined(_) => true,
            SuperPosition::Uncertain(_) => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up = 1,
    Down = 2,
    Left = 4,
    Right = 8,
}

const ALL_DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right
];

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

impl From<Direction> for Vector<isize, 2> {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::Up => [0, -1].into(),
            Direction::Down => [0, 1].into(),
            Direction::Left => [-1, 0].into(),
            Direction::Right => [1, 0].into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Obstruction,
    Horizontal,
    Vertical,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

const ALL_CELLS: [Cell; 7] = [
    Cell::Obstruction,
    Cell::Horizontal,
    Cell::Vertical,
    Cell::TopLeft,
    Cell::TopRight,
    Cell::BottomLeft,
    Cell::BottomRight,
];

#[derive(Debug, Clone, Copy, PartialEq)]
struct DirectionBitSet {
    bits: u8,
}

impl DirectionBitSet {
    fn accepts(&self, direction: Direction) -> bool {
        self.contains(direction.opposite())
    }

    fn contains(&self, direction: Direction) -> bool {
        (direction as u8 & self.bits) != 0
    }

    fn set(&mut self, direction: Direction, value: bool) {
        if value {
            self.bits |= direction as u8
        } else {
            self.bits &= !(direction as u8)
        }
    }

    fn none() -> Self {
        Self { bits: 0 }
    }

    fn all() -> Self {
        use Direction::*;
        Self {
            bits: Up as u8
                | Down as u8
                | Left as u8
                | Right as u8,
        }
    }
}

impl<const N: usize> From<&[Direction; N]> for DirectionBitSet {
    fn from(directions: &[Direction; N]) -> Self {
        let mut bits = 0u8;
        for direction in directions {
            bits |= *direction as u8;
        }
        Self { bits }
    }
}

impl From<&Cell> for DirectionBitSet {
    fn from(cell: &Cell) -> Self {
        use Direction::*;
        use Cell::*;
        match cell {
            Obstruction => Self::none(),
            Horizontal => Self::from(&[Left, Right]),
            Vertical => Self::from(&[Up, Down]),
            TopLeft => Self::from(&[Down, Right]),
            TopRight => Self::from(&[Down, Left]),
            BottomLeft => Self::from(&[Up, Right]),
            BottomRight => Self::from(&[Up, Left]),
        }
    }
}

struct Map(Array2D<SuperPosition<Cell, DirectionBitSet>>);

impl std::ops::Deref for Map {
    type Target = Array2D<SuperPosition<Cell, DirectionBitSet>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Map {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl FromStr for Map {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.find('\n').ok_or_else(|| anyhow!("Empty map"))?;
        let height = s.split('\n').count() - 1;
        let map = Array2D::new_from_iterator(
            width,
            height,
            s.chars()
                .filter(|c| *c != '\n')
                .map(|c| match c {
                    '.' => Ok(SuperPosition::Uncertain(DirectionBitSet::all())),
                    '#' => Ok(SuperPosition::Defined(Cell::Obstruction)),
                    '-' => Ok(SuperPosition::Defined(Cell::Horizontal)),
                    '|' => Ok(SuperPosition::Defined(Cell::Vertical)),
                    'F' => Ok(SuperPosition::Defined(Cell::TopLeft)),
                    '7' => Ok(SuperPosition::Defined(Cell::TopRight)),
                    'L' => Ok(SuperPosition::Defined(Cell::BottomLeft)),
                    'J' => Ok(SuperPosition::Defined(Cell::BottomRight)),
                    _ => Err(anyhow!("Unrecognised map cell: {c}"))
                })
                .collect::<Result<Vec<SuperPosition<Cell, DirectionBitSet>>, _>>()?
                .into_iter(),
        )?;

        Ok(Self(map))
    }
}

impl Map {
    // returns true if anything changed
    fn constrain_once(&mut self) -> bool {
        let mut anything_changed = false;

        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell_coords_u = Vector::new([col, row]);
                let cell_coords_i = Vector::new([col as isize, row as isize]);

                if self[cell_coords_u].is_definite() {
                    continue
                }

                for direction in ALL_DIRECTIONS {
                    let offset = Vector::from(direction);

                    let neighbour_coords = cell_coords_i + offset;
                    let neighbour_coords = Vector::new([
                        neighbour_coords[0] as usize, // wraps negative numbers to usize::MAX
                        neighbour_coords[1] as usize,
                    ]);

                    let neighbour = self.get(neighbour_coords);

                    let accepts_direction = match neighbour {
                        None => { false }
                        Some(SuperPosition::Defined(cell)) => { DirectionBitSet::from(cell).accepts(direction) }
                        Some(SuperPosition::Uncertain(directions)) => { directions.accepts(direction) }
                    };

                    match &mut self[cell_coords_u] {
                        SuperPosition::Defined(cell) => { unreachable!() },
                        SuperPosition::Uncertain(direction_bits) => {
                            direction_bits.set(direction, accepts_direction);
                        }
                    }
                }

                match &self[cell_coords_u] {
                    SuperPosition::Defined(cell) => { unreachable!() },
                    SuperPosition::Uncertain(direction_bits) => {
                        for cell in ALL_CELLS {
                            if *direction_bits == DirectionBitSet::from(&cell) {
                                self[cell_coords_u] = SuperPosition::Defined(cell);
                                anything_changed = true;
                                break;
                            }
                        }
                    }
                }
            }
        }
        anything_changed
    }

    fn constrain_fully(&mut self) {
        while self.constrain_once() {}
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell = self[[col, row].into()];
                let char = match cell {
                    SuperPosition::Uncertain(_) => { '.' }
                    SuperPosition::Defined(Cell::TopLeft) => { 'F' }
                    SuperPosition::Defined(Cell::Obstruction) => { '#' }
                    SuperPosition::Defined(Cell::Horizontal) => { '-' }
                    SuperPosition::Defined(Cell::Vertical) => { '|' }
                    SuperPosition::Defined(Cell::TopRight) => { '7' }
                    SuperPosition::Defined(Cell::BottomLeft) => { 'L' }
                    SuperPosition::Defined(Cell::BottomRight) => { 'J' }
                };

                write!(f, "{char}")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    Err(anyhow!("Not yet implemented"))
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    Err(anyhow!("Not yet implemented"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT_1: &str = "\
        ...#..\n\
        ......\n\
        F...F.\n\
        L..7..\n\
        ......\n\
        ...#..\n\
    ";

    const EXAMPLE_INPUT_1_CONSTRAIN_ONCE: &str = "\
        F.7#F7\n\
        L.....\n\
        F..JF.\n\
        L..7..\n\
        F.....\n\
        L.J#LJ\n\
    ";

    mod map {
        use super::*;

        #[test]
        fn can_parse_map() -> anyhow::Result<()> {
            use SuperPosition::*;
            use Cell::*;

            let map = Map::from_str(EXAMPLE_INPUT_1)?;

            let dot = Uncertain(DirectionBitSet::all());
            let obs = Defined(Obstruction);
            let tl = Defined(TopLeft);
            let bl = Defined(BottomLeft);
            let tr = Defined(TopRight);

            assert_eq!(*map, Array2D::new_from_iterator(6, 6, [
                dot, dot, dot, obs, dot, dot,
                dot, dot, dot, dot, dot, dot,
                tl , dot, dot, dot, tl , dot,
                bl , dot, dot, tr , dot, dot,
                dot, dot, dot, dot, dot, dot,
                dot, dot, dot, obs, dot, dot,
            ].into_iter())?);

            Ok(())
        }

        #[test]
        fn can_format_map() -> anyhow::Result<()> {
            let map = Map::from_str(EXAMPLE_INPUT_1)?;
            assert_eq!(map.to_string(), EXAMPLE_INPUT_1);
            Ok(())
        }

        #[test]
        fn can_constrain_once() -> anyhow::Result<()> {
            let mut map = Map::from_str(EXAMPLE_INPUT_1)?;
            map.constrain_once();

            assert_eq!(map.to_string(), EXAMPLE_INPUT_1_CONSTRAIN_ONCE);
            Ok(())
        }
    }

    mod part1 {
        use super::*;
    }

    mod part2 {
        use super::*;
    }
}