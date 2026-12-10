use std::fmt::Display;
use std::str::FromStr;
use anyhow::anyhow;
use crate::common::{Array2D, Vector};
use crate::declare_day;

declare_day!(9);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up = 1,
    Down = 2,
    Left = 4,
    Right = 8,
}

struct DirectionSet {
    bits: u8,
}

impl DirectionSet {
    fn none() -> Self { Self { bits: 0 } }

    fn contains(&self, direction: Direction) -> bool {
        self.bits & direction as u8 != 0
    }
}

impl<const N: usize> From<&[Direction; N]> for DirectionSet {
    fn from(value: &[Direction; N]) -> Self {
        let mut bits = 0;
        for direction in value {
            bits |= *direction as u8;
        }
        Self { bits }
    }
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
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

const ALL_CELLS: [Cell; 7] = [
    Cell::Obstruction,
    Cell::Vertical,
    Cell::Horizontal,
    Cell::TopLeft,
    Cell::TopRight,
    Cell::BottomLeft,
    Cell::BottomRight,
];

impl Cell {
    fn accepts_connection(&self, direction: Direction) -> bool {
        self.get_directions().contains(direction.opposite())
    }

    fn get_directions(&self) -> DirectionSet {
        use Direction::*;
        match self {
            Cell::Obstruction => DirectionSet::none(),
            Cell::Horizontal => DirectionSet::from(&[Left, Right]),
            Cell::Vertical => DirectionSet::from(&[Up, Down]),
            Cell::TopLeft => DirectionSet::from(&[Down, Right]),
            Cell::TopRight => DirectionSet::from(&[Down, Left]),
            Cell::BottomLeft => DirectionSet::from(&[Up, Right]),
            Cell::BottomRight => DirectionSet::from(&[Up, Left]),
        }
    }

    fn get_cost(&self) -> usize {
        use Cell::*;
        match self {
            Obstruction => 0,
            Vertical => 2,
            Horizontal => 3,
            TopLeft => 5,
            TopRight => 7,
            BottomLeft => 11,
            BottomRight => 13,
        }
    }
}

#[derive(Debug, Clone)]
struct Map(Array2D<Option<Cell>>);

impl std::ops::Deref for Map {
    type Target = Array2D<Option<Cell>>;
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
                    '.' => Ok(None),
                    '#' => Ok(Some(Cell::Obstruction)),
                    '-' => Ok(Some(Cell::Horizontal)),
                    '|' => Ok(Some(Cell::Vertical)),
                    'F' => Ok(Some(Cell::TopLeft)),
                    '7' => Ok(Some(Cell::TopRight)),
                    'L' => Ok(Some(Cell::BottomLeft)),
                    'J' => Ok(Some(Cell::BottomRight)),
                    _ => Err(anyhow!("Unrecognised map cell: {c}"))
                })
                .collect::<Result<Vec<_>, _>>()?
                .into_iter(),
        )?;

        Ok(Self(map))
    }
}

impl Map {
    // returns Ok(true) if anything changed
    // returns Ok(false) if nothing changed
    // returns Err(()) if any cells have no valid states
    fn constrain_once(&mut self) -> Result<bool, anyhow::Error> {
        let mut anything_changed = false;
        let mut new_self = self.clone();

        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell_coords_u = Vector::new([col, row]);
                let cell_coords_i = cell_coords_u.map(|v| v as isize);

                if self[cell_coords_u].is_some() {
                    continue;
                }

                let possible_cells = ALL_CELLS[1..]
                    .iter()
                    .filter(|cell|
                        ALL_DIRECTIONS
                            .iter()
                            .map(|dir| (*dir, cell.get_directions().contains(*dir)))
                            .all(|(dir, expected)|
                                self
                                    .get((cell_coords_i + Vector::from(dir)).map(|v| v as usize))
                                    .map(|cell| match cell {
                                        None => expected,
                                        Some(cell) => cell.accepts_connection(dir),
                                    })
                                    .unwrap_or(false) // the next cell doesn't exist, so it cannot accept
                                 == expected
                            )
                    )
                    .cloned()
                    .collect::<Vec<Cell>>();

                if possible_cells.len() == 0 {
                    return Err(anyhow!("Cell {cell_coords_u} has no valid states"))
                }

                if possible_cells.len() == 1 {
                    new_self[cell_coords_u] = Some(possible_cells[0]);
                    anything_changed = true;
                }
            }
        }

        if anything_changed {
            *self = new_self
        }

        Ok(anything_changed)
    }

    fn constrain_fully(&mut self) -> Result<(), anyhow::Error> {
        while self.constrain_once()? {}
        Ok(())
    }

    fn is_cell_valid(&self, coords: Vector<usize, 2>) -> bool {
        for row in -1isize..=1 {
            for col in -1isize..=1 {
                let offset = Vector::new([col, row]);
                let cell_coords_i = coords.map(|v| v as isize) + offset;
                let cell_coords_u = cell_coords_i.map(|v| v as usize);

                let cell = match self.get(cell_coords_u) {
                    None | Some(None) => continue,
                    Some(Some(cell)) => cell
                };

                let all_neighbours_accept_connections = ALL_DIRECTIONS
                    .iter()
                    .filter(|dir| cell.get_directions().contains(**dir))
                    .all(|dir| {
                        let neighbour_coords = cell_coords_i + Vector::from(*dir);
                        let neighbour_cell = self
                            .get(neighbour_coords.map(|v| v as usize));

                        match neighbour_cell {
                            None => false,
                            Some(None) => true,
                            Some(Some(cell)) => cell.accepts_connection(*dir),
                        }
                    });

                if !all_neighbours_accept_connections {
                    return false
                }
            }
        }

        true
    }

    fn is_solved(&self) -> bool {
        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell_coords_u = Vector::new([col, row]);
                if self[cell_coords_u].is_none() {
                    return false
                }
            }
        }

        let mut walker = Vector::new([0, 0]);

        // initialise the walker (e.g. find the first cell it can start walking from)
        loop {
            match self.get(walker) {
                None => return false,
                Some(None) => unreachable!("We already checked that every cell is non-none"),
                Some(Some(Cell::Obstruction)) => {
                    walker[0] += 1;
                    if walker[0] >= self.width() {
                        walker[0] = 0;
                        walker[1] += 1;
                    }
                },
                _ => break
            }
        }

        match self.get(walker) {
            None |
            Some(None) => return false,
            _ => {},
        }

        let mut visited = Array2D::new_with_value(self.width(), self.height(), false);

        let mut direction = *ALL_DIRECTIONS
            .iter()
            .filter(|dir| self[walker].unwrap().get_directions().contains(**dir))
            .next()
            .unwrap();

        loop {
            visited[walker] = true;

            direction = *ALL_DIRECTIONS
                .iter()
                .filter(|dir| **dir != direction.opposite())
                .filter(|dir| self[walker].unwrap().get_directions().contains(**dir))
                .next()
                .unwrap();

            walker = (walker.map(|v| v as isize) + direction.into()).map(|v| v as usize);

            if visited[walker] {
                break
            }
        }

        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell_coords = Vector::new([col, row]);
                match (self[cell_coords], visited[cell_coords]) {
                    (Some(Cell::Obstruction), _) => continue,
                    (Some(_), false) => return false,
                    _ => {},
                }
            }
        }

        true
    }

    fn has_loop_starting_at(&self, starting_point: Vector<usize, 2>) -> bool {
        if self[starting_point].is_none() {
            return false
        }

        let mut walker = starting_point;
        let mut direction = *ALL_DIRECTIONS
            .iter()
            .filter(|dir| self[walker].unwrap().get_directions().contains(**dir))
            .next()
            .unwrap();

        loop {
            walker = (walker.map(|v| v as isize) + direction.into()).map(|v| v as usize);

            if self[walker].is_none() {
                return false
            }

            if walker == starting_point {
                return true
            }

            direction = *ALL_DIRECTIONS
                .iter()
                .filter(|dir| **dir != direction.opposite())
                .filter(|dir| self[walker].unwrap().get_directions().contains(**dir))
                .next()
                .unwrap();
        }
    }

    fn solve(&mut self) -> bool {
        if self.is_solved() {
            return true
        }

        let empty_cells =
            (0..self.height())
                .map(|row| (0..self.width())
                    .map(move |col| Vector::from([col, row])))
                .flatten()
                .filter(|coords| self[*coords].is_none())
                .collect::<Vec<_>>();

        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell_coords = Vector::new([col, row]);
                if self[cell_coords].is_some() {
                    continue
                }

                'cell_loop: for cell in &ALL_CELLS[1..] {
                    // check if this cell can go in this space
                    for direction in ALL_DIRECTIONS.iter() {
                        let requires_connection = cell.get_directions().contains(*direction);

                        let neighbour_coords = (cell_coords.map(|v| v as isize) + Vector::from(*direction)).map(|v| v as usize);
                        let neighbour = self.get(neighbour_coords);

                        let neighbour_requires_connection = match neighbour {
                            None => false, // we've hit an edge, they don't accept connections
                            Some(None) => continue, // we've reach an undecided cell, that's fine either way, move onto the next direction
                            Some(Some(neighbour)) => neighbour.accepts_connection(*direction),
                        };

                        if requires_connection != neighbour_requires_connection {
                            continue 'cell_loop;
                        }
                    }

                    self[cell_coords] = Some(*cell);
                    if self.has_loop_starting_at(cell_coords) {
                        if self.is_solved() {
                            return true
                        }
                    } else {
                        if self.solve() {
                            return true
                        }
                    }

                    // reset cells that were empty and may have been filled prematurely
                    for empty_cell in &empty_cells {
                        self[*empty_cell] = None;
                    }
                }

                self[cell_coords] = None;
                return false // we found a cell with no valid value, this can't be solved
            }
        }

        false
    }

    fn location_cost(coords: Vector<usize, 2>) -> usize {
        1 + coords[1] + coords[0] * 1000
    }

    fn get_print_time(&self) -> usize {
        (0..self.height())
            .map(|row| (0..self.width())
                .flat_map(move |col| {
                    let location = Vector::new([col, row]);
                    let cell_cost = match self[location] {
                        None => return None,
                        Some(cell) => cell.get_cost(),
                    };

                    Some(Self::location_cost(location) * cell_cost)
                })
            )
            .flatten()
            .sum()
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell = self[[col, row].into()];
                let char = match cell {
                    None => { '.' }
                    Some(Cell::TopLeft) => { 'F' }
                    Some(Cell::Obstruction) => { '#' }
                    Some(Cell::Horizontal) => { '-' }
                    Some(Cell::Vertical) => { '|' }
                    Some(Cell::TopRight) => { '7' }
                    Some(Cell::BottomLeft) => { 'L' }
                    Some(Cell::BottomRight) => { 'J' }
                };

                write!(f, "{char}")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    let mut map = Map::from_str(input)?;
    map.constrain_fully()?;
    let print_time = map.get_print_time();
    Ok(print_time.to_string())
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    let mut map = Map::from_str(input)?;
    map.constrain_fully()?;
    map.solve();
    let print_time = map.get_print_time();
    Ok(print_time.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT_TRIVIAL: &str = "\
        ...\n\
        .#.\n\
        ...\n\
    ";

    const EXAMPLE_INPUT_TRIVIAL_FULLY_CONSTRAINED: &str = "\
        F-7\n\
        |#|\n\
        L-J\n\
    ";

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

    const EXAMPLE_INPUT_1_FULLY_CONSTRAINED: &str = "\
        F-7#F7\n\
        L.....\n\
        F..JF.\n\
        L..7..\n\
        F.....\n\
        L-J#LJ\n\
    ";

    const EXAMPLE_INPUT_1_SOLVED: &str = "\
        F-7#F7\n\
        L7|FJ|\n\
        FJLJFJ\n\
        L7F7L7\n\
        FJ|L7|\n\
        L-J#LJ\n\
    ";

    const EXAMPLE_INPUT_2: &str = "\
        ..........\n\
        .|.F..|...\n\
        ..|....-..\n\
        ...L.F-..J\n\
        L...#...-.\n\
        .....-...|\n\
        ..7#L..|..\n\
        |.........\n\
        ..||..-.-.\n\
        ..........\n\
    ";

    const EXAMPLE_INPUT_2_FULLY_CONSTRAINED: &str = "\
        F7F-.....7\n\
        |||F..|L..\n\
        ..||FJL-..\n\
        ...LJF-..J\n\
        L..7#L..-7\n\
        F..JF-.F7|\n\
        |F7#L..|||\n\
        |||F...JLJ\n\
        ||||..---7\n\
        LJLJL----J\n\
    ";

    const EXAMPLE_INPUT_2_SOLVED: &str = "\
        F7F-7F7F-7\n\
        |||FJ||L7|\n\
        ||||FJL-J|\n\
        |LJLJF---J\n\
        L--7#L---7\n\
        F--JF-7F7|\n\
        |F7#L7||||\n\
        |||F7|LJLJ\n\
        |||||L---7\n\
        LJLJL----J\n\
    ";

    mod map {
        use super::*;

        #[test]
        fn can_parse_map() -> anyhow::Result<()> {
            use Cell::*;

            let map = Map::from_str(EXAMPLE_INPUT_1)?;

            let dot = None;
            let obs = Some(Obstruction);
            let tl = Some(TopLeft);
            let bl = Some(BottomLeft);
            let tr = Some(TopRight);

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
            map.constrain_once()?;

            assert_eq!(map.to_string(), EXAMPLE_INPUT_1_CONSTRAIN_ONCE);
            Ok(())
        }

        #[test]
        fn can_bridge_gaps() -> anyhow::Result<()> {
            let mut map = Map::from_str("\
                F.7\n\
                .#.\n\
                L.J\n\
            ")?;

            map.constrain_fully()?;

            assert_eq!(
                map.to_string(),
                "\
                F-7\n\
                |#|\n\
                L-J\n\
                "
            );

            Ok(())
        }

        #[test]
        fn can_constrain_fully() -> anyhow::Result<()> {
            let mut map = Map::from_str(EXAMPLE_INPUT_1)?;
            map.constrain_fully()?;
            assert_eq!(map.to_string(), EXAMPLE_INPUT_1_FULLY_CONSTRAINED);
            Ok(())
        }

        #[test]
        fn can_constrain_fully_2() -> anyhow::Result<()> {
            let mut map = Map::from_str(EXAMPLE_INPUT_2)?;
            map.constrain_fully()?;
            assert_eq!(map.to_string(), EXAMPLE_INPUT_2_FULLY_CONSTRAINED);
            Ok(())
        }

        #[test]
        fn can_get_print_time() -> anyhow::Result<()> {
            let map = Map::from_str("\
                F-7\n\
                |#|\n\
                L-J\n\
            ")?;
            let print_time = map.get_print_time();
            assert_eq!(print_time, 50104);
            Ok(())
        }

        #[test]
        fn can_get_print_time_2() -> anyhow::Result<()> {
            let map = Map::from_str(EXAMPLE_INPUT_2_FULLY_CONSTRAINED)?;
            let print_time = map.get_print_time();
            assert_eq!(print_time, 1853455);
            Ok(())
        }

        #[test]
        fn can_solve_trivial() -> anyhow::Result<()> {
            let mut map = Map::from_str(EXAMPLE_INPUT_TRIVIAL)?;
            map.constrain_fully()?;
            map.solve();
            assert_eq!(map.to_string(), EXAMPLE_INPUT_TRIVIAL_FULLY_CONSTRAINED);
            Ok(())
        }

        #[test]
        fn can_solve_1() -> anyhow::Result<()> {
            let mut map = Map::from_str(EXAMPLE_INPUT_1)?;
            map.constrain_fully()?;
            map.solve();
            assert_eq!(map.to_string(), EXAMPLE_INPUT_1_SOLVED);
            Ok(())
        }

        #[test]
        fn can_solve_2() -> anyhow::Result<()> {
            let mut map = Map::from_str(EXAMPLE_INPUT_2)?;
            map.constrain_fully()?;
            map.solve();
            assert_eq!(map.to_string(), EXAMPLE_INPUT_2_SOLVED);
            Ok(())
        }

        #[test]
        fn can_check_if_solved_1() -> anyhow::Result<()> {
            let map = Map::from_str(EXAMPLE_INPUT_1)?;
            assert_eq!(map.is_solved(), false);
            Ok(())
        }

        #[test]
        fn can_check_if_solved_2() -> anyhow::Result<()> {
            let map = Map::from_str(EXAMPLE_INPUT_1_SOLVED)?;
            assert_eq!(map.is_solved(), true);
            Ok(())
        }
    }

    mod part1 {
        use super::*;

        #[test]
        fn test_1() -> anyhow::Result<()> {
            let input = "\
                ...\n\
                .#.\n\
                ...\n\
            ";
            assert_eq!(part1(input)?, "50104");
            Ok(())
        }

        #[test]
        fn test_2() -> anyhow::Result<()> {
            assert_eq!(part1(EXAMPLE_INPUT_2)?, "1853455");
            Ok(())
        }
    }

    mod part2 {
        use super::*;

        #[test]
        fn test_1() -> anyhow::Result<()> {
            assert_eq!(part2(EXAMPLE_INPUT_1)?, "662985");
            Ok(())
        }

        #[test]
        fn test_2() -> anyhow::Result<()> {
            assert_eq!(part2(EXAMPLE_INPUT_2)?, "2663193");
            Ok(())
        }
    }
}