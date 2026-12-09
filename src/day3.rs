use std::ops::{Deref, DerefMut};
use std::os::unix::raw::off_t;
use std::str::FromStr;
use thiserror::Error;
use crate::common::{Array2D, Array2DConstructionError, Vector};
use crate::declare_day;

declare_day!(3);

struct Table(Array2D<bool>);

impl Deref for Table {
    type Target = Array2D<bool>;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl DerefMut for Table {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

#[derive(Debug, Error)]
enum TableParseError {
    #[error("Unexpected character: {0}")]
    InvalidChar(char),
    #[error("Non-square table input")]
    NonSquare,
}

impl FromStr for Table {
    type Err = TableParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let side_length = s.find('\n').ok_or(TableParseError::NonSquare)?;
        let array2d = match Array2D::new_from_iterator(
            side_length,
            side_length,
            s.chars()
                .flat_map(|c| match c {
                    '.' => Some(Ok(false)),
                    '#' => Some(Ok(true)),
                    '\n' => None,
                    _ => Some(Err(TableParseError::InvalidChar(c))),
                })
                .collect::<Result<Vec<_>, TableParseError>>()?
                .into_iter(),
        ) {
            Ok(array2d) => array2d,
            Err(Array2DConstructionError::WrongSize { .. }) => return Err(TableParseError::NonSquare),
        };

        Ok(Self(array2d))
    }
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    let table = input.parse::<Table>()?;
    let mut square_count = 0;

    for row in 0..table.height() - 1 {
        for col in 0..table.width() - 1 {
            let top_left = [col, row].into();
            if !table[top_left] { continue }

            let max_side_length = usize::min(
                table.width() - col,
                table.height() - row,
            );

            let top_right = Vector::new([1, 0]);
            let bottom_right = Vector::new([1, 1]);
            let bottom_left = Vector::new([0, 1]);

            for side_length in 1..max_side_length {
                if !table[top_left + top_right * side_length.into()] { continue }
                if !table[top_left + bottom_right * side_length.into()] { continue }
                if !table[top_left + bottom_left * side_length.into()] { continue }
                square_count += 1;
            }
        }
    }

    Ok(square_count.to_string())
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    let table = input.parse::<Table>()?;
    let mut square_count = 0;

    for row in 0..table.height() - 1 {
        for col in 0..table.width() - 1 {
            let max_side_length = usize::min(
                table.width() - col,
                table.height() - row,
            );

            for side_length in 1..max_side_length {
                for gradient in 0..side_length {
                    if !table[[col + gradient, row].into()] { continue }
                    if !table[[col + side_length, row + gradient].into()] { continue }
                    if !table[[col + side_length - gradient, row + side_length].into()] { continue }
                    if !table[[col, row + side_length - gradient].into()] { continue }
                    square_count += 1;
                }
            }
        }
    }

    Ok(square_count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    mod part1 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            let result = part1("\
                #...#\n\
                .....\n\
                .....\n\
                .....\n\
                #...#\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test2() -> anyhow::Result<()> {
            let result = part1("\
                .#..#\n\
                .....\n\
                .....\n\
                .#..#\n\
                .....\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test3() -> anyhow::Result<()> {
            let result = part1("\
                .....\n\
                .....\n\
                .##..\n\
                .##..\n\
                .....\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test4() -> anyhow::Result<()> {
            let result = part1("\
                #.###\n\
                .##.#\n\
                ##.##\n\
                .#.#.\n\
                .##.#\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test5() -> anyhow::Result<()> {
            let result = part1("\
                #..#\n\
                .##.\n\
                .##.\n\
                #..#\n\
            ")?;

            assert_eq!(result, "2");
            Ok(())
        }

        #[test]
        fn test6() -> anyhow::Result<()> {
            let result = part1("\
                #...#\n\
                .....\n\
                ..#.#\n\
                .....\n\
                #.#.#\n\
            ")?;

            assert_eq!(result, "2");
            Ok(())
        }

        #[test]
        fn test7() -> anyhow::Result<()> {
            let result = part1("\
                #...#..\n\
                .......\n\
                ..#...#\n\
                .......\n\
                #...#..\n\
                .......\n\
                ..#...#\n\
            ")?;

            assert_eq!(result, "2");
            Ok(())
        }

        #[test]
        fn test8() -> anyhow::Result<()> {
            let result = part1("\
                .##..\n\
                .##.#\n\
                .....\n\
                #.##.\n\
                ..##.\n\
            ")?;

            assert_eq!(result, "2");
            Ok(())
        }

        #[test]
        fn test9() -> anyhow::Result<()> {
            let result = part1("\
                #.#.#\n\
                .....\n\
                #.#.#\n\
                .....\n\
                #.#.#\n\
            ")?;

            assert_eq!(result, "5");
            Ok(())
        }

        #[test]
        fn test10() -> anyhow::Result<()> {
            let result = part1("\
                #####\n\
                #####\n\
                #####\n\
                #####\n\
                #####\n\
            ")?;

            assert_eq!(result, "30");
            Ok(())
        }
    }

    mod part2 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            let result = part2("\
                #...#\n\
                .....\n\
                .....\n\
                .....\n\
                #...#\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test2() -> anyhow::Result<()> {
            let result = part2("\
                .#...\n\
                ....#\n\
                .....\n\
                #....\n\
                ...#.\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test3() -> anyhow::Result<()> {
            let result = part2("\
                ..#..\n\
                .....\n\
                #...#\n\
                .....\n\
                ..#..\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test4() -> anyhow::Result<()> {
            let result = part2("\
                #.###\n\
                .##.#\n\
                ##.##\n\
                .#.#.\n\
                .##.#\n\
            ")?;

            assert_eq!(result, "5");
            Ok(())
        }

        #[test]
        fn test5() -> anyhow::Result<()> {
            let result = part2("\
                ....#..\n\
                .......\n\
                #......\n\
                .......\n\
                ......#\n\
                .......\n\
                ..#....\n\
            ")?;

            assert_eq!(result, "1");
            Ok(())
        }

        #[test]
        fn test6() -> anyhow::Result<()> {
            let result = part2("\
                #.#.#\n\
                .....\n\
                #.#.#\n\
                .....\n\
                #.#.#\n\
            ")?;

            assert_eq!(result, "6");
            Ok(())
        }

        #[test]
        fn test7() -> anyhow::Result<()> {
            let result = part2("\
                #######\n\
                #######\n\
                #######\n\
                #######\n\
                #######\n\
                #######\n\
                #######\n\
            ")?;

            assert_eq!(result, "196");
            Ok(())
        }
    }
}
