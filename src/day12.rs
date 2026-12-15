use std::collections::HashMap;
use std::str::FromStr;
use anyhow::{anyhow, Context};
use crate::common::{Array2D, Vector};
use crate::declare_day;

declare_day!(12);

type RoomName = char;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Floor,
    Wall,
}

#[derive(Debug, Clone, PartialEq)]
struct Room {
    recursive: Array2D<RoomName>,
    mundane: Array2D<Cell>,
}

#[derive(Debug)]
struct RoomLookup {
    size: Vector<usize, 2>,
    rooms: HashMap<RoomName, Room>,
}

impl FromStr for RoomLookup {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rooms = s.split("\n\n\n")
            .map(|s| {
                let mut parts = s.split("\n\n");

                let generic_error = format!("Failed to parse: {s}");
                let name = regex::regex!(r#"Room "(.)":"#)
                    .captures(parts.next().context(generic_error.clone())?)
                    .context(generic_error.clone())?
                    .get(1)
                    .context(generic_error.clone())?
                    .as_str()
                    .chars()
                    .next()
                    .context(generic_error.clone())?;

                let recursive = parts.next().unwrap();
                let mundane = parts.next().unwrap();

                let width = recursive.find("\n")
                    .context(format!("Unable to parse {s} as a Room"))?;

                let height = recursive.lines().count();

                let recursive = Array2D::new_from_iterator(
                    width, height,
                    recursive
                        .chars()
                        .filter(|c| *c != '\n')
                )?;

                let mundane = Array2D::new_from_iterator(
                    width, height,
                    mundane
                        .chars()
                        .flat_map(|c| match c {
                            '#' => Some(Ok(Cell::Wall)),
                            '.' => Some(Ok(Cell::Floor)),
                            c => {
                                if c.is_whitespace() {
                                    None
                                } else {
                                    Some(Err(anyhow!("Invalid cell character: {c}")))
                                }
                            },
                        })
                        .collect::<anyhow::Result<Vec<Cell>>>()?
                        .into_iter()
                )?;

                Ok((name, Room { recursive, mundane }))
            })
            .collect::<anyhow::Result<HashMap<_, _>>>()?;

        let size = rooms.iter().next().context("No rooms were parsed")?.1.mundane.size();

        #[cfg(debug_assertions)]
        for (_, room) in &rooms {
            assert_eq!(room.mundane.size(), size);
            assert_eq!(room.recursive.size(), size);
        }

        Ok(Self { size, rooms })
    }
}

impl RoomLookup {
    fn expand(&self, room_name: RoomName, recursions: usize) -> anyhow::Result<Array2D<Cell>> {
        let root = &self.rooms.get(&room_name)
            .context(format!("Room missing: {room_name}"))?
            .recursive;

        let mut recursed = root.clone();
        for _ in 0..recursions {
            recursed = self.expand_recursive(&recursed)?;
        }

        self.expand_mundane(&recursed)
    }

    fn expand_mundane(&self, room: &Array2D<RoomName>) -> anyhow::Result<Array2D<Cell>> {
        let size = room.size() * self.size;
        Array2D::try_from_fn(
            size[0], size[1],
            |coords| {
                let room_name = &room[coords / room.size()];

                let room = &self.rooms.get(room_name)
                    .context(format!("Room missing: {room_name}"))?
                    .mundane;

                Ok(room[coords % room.size()])
            }
        )
    }

    fn expand_recursive(&self, room: &Array2D<RoomName>) -> anyhow::Result<Array2D<RoomName>> {
        let size = room.size() * self.size;
        Array2D::try_from_fn(
            size[0], size[1],
            |coords| {
                let room_name = &room[coords / room.size()];

                let room = &self.rooms.get(room_name)
                    .context(format!("Room missing: {room_name}"))?
                    .recursive;

                Ok(room[coords % room.size()])
            }
        )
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

    const EXAMPLE_INPUT: &str = r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
    "#;

    mod common {
        use super::*;

        #[test]
        fn can_parse_example() {
            let room_lookup = RoomLookup::from_str(EXAMPLE_INPUT).unwrap();

            assert_eq!(
                room_lookup.rooms[&'T'].recursive,
                Array2D::new_from_array(
                    5, 5,
                    [
                        '9', '2', 't', 't', '9',
                        '2', '9', '2', '9', 't',
                        'T', 'T', 't', '2', 'T',
                        't', 't', 't', '2', '9',
                        '9', '9', 't', '9', 't',
                    ]
                )
            );

            use Cell::{ Wall as W, Floor as F };
            assert_eq!(
                room_lookup.rooms[&'T'].mundane,
                Array2D::new_from_array(
                    5, 5,
                    [
                        W, W, F, W, W,
                        W, W, F, F, W,
                        F, F, W, F, F,
                        W, F, F, F, W,
                        W, W, F, W, W,
                    ]
                )
            );
        }

        #[test]
        fn can_expand_mundane() {
            let room_lookup = RoomLookup::from_str(EXAMPLE_INPUT).unwrap();
            let room = room_lookup.expand('T', 0).unwrap();

            const EXPANDED_STR: &str ="\
##.####.####.####.####.##
###.##..####..###..####.#
..#....#....#....#....#..
#.#####..##..###..###.###
##.####.####.####.####.##
##.####.####.####.####.##
#..#####.##..#####.###..#
..#....#....#....#....#..
##..##.#####..##.####..##
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..####..#
..#....#....#....#....#..
#...##...##..####..##...#
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..#####.#
..#....#....#....#....#..
#..###..###..####..##.###
##.####.####.####.####.##
##.####.####.####.####.##
###.####.###..####.###..#
..#....#....#....#....#..
#.####.####..###.####..##
##.####.####.####.####.##
";

            assert_eq!(
                room,
                Array2D::<Cell>::new_from_iterator(
                    25, 25,
                    EXPANDED_STR.chars()
                        .filter(|c| !c.is_whitespace())
                        .map(|c| match c {
                            '.' => Ok(Cell::Floor),
                            '#' => Ok(Cell::Wall),
                            _ => Err(anyhow!("Invalid character: {c}"))
                        })
                        .collect::<anyhow::Result<Vec<Cell>>>()
                        .unwrap()
                        .into_iter()
                ).unwrap()
            );
        }

        #[test]
        fn can_expand_recursive() {
            let room_lookup = RoomLookup::from_str(EXAMPLE_INPUT).unwrap();
            let room = &room_lookup.rooms[&'T'].recursive;
            let expanded = room_lookup.expand_recursive(room).unwrap();

            const EXPECTED: &str = "\
9222992299t9tt9t9tt992229
ttt9t222t29t2tt9t2ttttt9t
t2ttt222t2t9t9tt9t9tt2ttt
t9t299t222tt22ttt22tt9t29
9tt9t292299tt299tt299tt9t
92299922299229992229t9tt9
222t2ttt9t222t2ttt9t9t2tt
222t2t2ttt222t2t2tttt9t9t
9t222t9t299t222t9t29tt22t
292299tt9t292299tt9t9tt29
92tt992tt9t9tt99229992tt9
2929t2929t9t2tt222t22929t
TTt2TTTt2Tt9t9t222t2TTt2T
ttt29ttt29tt22t9t222ttt29
99t9t99t9t9tt292922999t9t
t9tt9t9tt9t9tt99229992229
9t2tt9t2tt9t2tt222t2ttt9t
t9t9tt9t9tt9t9t222t2t2ttt
tt22ttt22ttt22t9t222t9t29
9tt299tt299tt29292299tt9t
9222992229t9tt992229t9tt9
ttt9tttt9t9t2ttttt9t9t2tt
t2tttt2tttt9t9tt2tttt9t9t
t9t29t9t29tt22tt9t29tt22t
9tt9t9tt9t9tt299tt9t9tt29
";

            let expected = Array2D::new_from_iterator(
                25, 25,
                EXPECTED
                    .chars()
                    .filter(|c| !c.is_whitespace())
            ).unwrap();

            assert_eq!(expected, expanded);
        }

        #[test]
        fn can_expand_one_recursion() {
            let room_lookup = RoomLookup::from_str(EXAMPLE_INPUT).unwrap();
            let room = room_lookup.expand('T', 1).unwrap();

            const TOP_LEFT_CORNER: &str = "\
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
###.##..###..###..#####.####.##..###..#####.####.###..####.###..###..#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.#####..###..###..##.####.#####..###..##.####.####..###.####..###..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..###..###..####.###..##..###..###..####..##..#####.###..##..####..#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###..###..###.####..####..###..###..##..####..##.####..####..##..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..##..####..###..###..##..###..###..####..##..####..####.###..####.#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..####..##..###..###..####..###..###..##..####..##..###.####..###.###
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..####.###..##..#####.####.###..##..###..###..####..###..##..###..##
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###.####..####..##.####.####..####..###..###..##..###..####..###..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
###.###..###..####.###..##..#####.##..###..#####.####.###..###..##..##
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.####..###..###.####..####..##.#####..###..##.####.####..###..####..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
            ";

            let expected = Array2D::new_from_iterator(
                70, 26,
                TOP_LEFT_CORNER.chars()
                    .filter(|c| !c.is_whitespace())
                    .map(|c| match c {
                        '.' => Ok(Cell::Floor),
                        '#' => Ok(Cell::Wall),
                        _ => Err(anyhow!("Invalid character: {c}"))
                    })
                    .collect::<anyhow::Result<Vec<Cell>>>()
                    .unwrap()
                    .into_iter()
            ).unwrap();

            let actual = Array2D::from_fn(
                expected.width(), expected.height(),
                |coords| room[coords]
            );

            println!("Expected:");
            for row in expected.rows() {
                println!("{}", row.iter()
                    .map(|cell| match cell {
                        Cell::Floor => '.',
                        Cell::Wall => '#',
                    })
                    .collect::<String>());
            }

            println!();
            println!("Actual:");
            for row in actual.rows() {
                println!("{}", row.iter()
                    .map(|cell| match cell {
                        Cell::Floor => '.',
                        Cell::Wall => '#',
                    })
                    .collect::<String>());
            }

            assert_eq!(expected, actual);
        }
    }
}
