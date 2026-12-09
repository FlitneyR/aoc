use std::str::FromStr;
use anyhow::anyhow;
use crate::common::Array2D;
use crate::declare_day;

declare_day!(9);

#[derive(Debug, PartialEq)]
enum SuperPosition<DefiniteType, UncertainType> {
    Defined(DefiniteType),
    Uncertain(UncertainType),
}

#[derive(Debug, PartialEq)]
enum Direction {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
}

#[derive(Debug, PartialEq)]
enum Cell {
    Obstruction,
    Horizontal,
    Vertical,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, PartialEq)]
struct DirectionBitSet {
    bits: u8,
}

impl DirectionBitSet {
    pub fn all() -> Self {
        use Direction::*;
        Self {
            bits: Up as u8
                | Down as u8
                | Left as u8
                | Right as u8,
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

    mod map {
        use super::*;

        #[test]
        fn can_parse_map() -> anyhow::Result<()> {
            let map = Map::from_str(EXAMPLE_INPUT_1)?;

            assert_eq!(map[[0, 0].into()], SuperPosition::Uncertain(DirectionBitSet::all()));
            assert_eq!(map[[3, 0].into()], SuperPosition::Defined(Cell::Obstruction));
            assert_eq!(map[[0, 2].into()], SuperPosition::Defined(Cell::TopLeft));
            assert_eq!(map[[0, 3].into()], SuperPosition::Defined(Cell::BottomLeft));
            assert_eq!(map[[3, 3].into()], SuperPosition::Defined(Cell::TopRight));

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