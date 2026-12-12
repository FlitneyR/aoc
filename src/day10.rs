use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use crate::common::{Array2D, Vector};
use crate::declare_day;

declare_day!(10);

#[derive(Clone, Debug, PartialEq)]
enum CellType {
    Path,
    Crystal,
    Shelter,
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    North,
    South,
    East,
    West,
}

const ALL_DIRECTIONS: &[Direction] = &[
    Direction::North,
    Direction::South,
    Direction::East,
    Direction::West,
];

impl From<Direction> for Vector<isize, 2> {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::North => [0, -1].into(),
            Direction::South => [0, 1].into(),
            Direction::East => [1, 0].into(),
            Direction::West => [-1, 0].into(),
        }
    }
}

#[derive(Debug, Clone)]
struct State {
    cells: Array2D<CellType>,
    robots: Vec<Vector<isize, 2>>,
}

impl FromStr for State {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s
            .lines()
            .next()
            .unwrap_or("")
            .len();

        let height = s
            .lines()
            .count();

        let chars = Array2D::new_from_iterator(
            width,
            height,
            s.chars().filter(|c| ".@#S".contains(*c))
        )?;

        let cells = chars
            .map(|_, c| match *c {
                '@' | // robots must be standing on a path
                '.' => CellType::Path,
                '#' => CellType::Crystal,
                'S' => CellType::Shelter,
                _ => unreachable!(),
            });

        let robots = chars
            .iter()
            .filter(|(_, c)| **c == '@')
            .map(|(coords, _)| coords.map(|v| v as isize))
            .collect();

        Ok(Self { cells, robots })
    }
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut chars = self.cells.map(|_, cell| match cell {
            CellType::Path => '.',
            CellType::Crystal => '#',
            CellType::Shelter => 'S',
        });

        for robot in &self.robots {
            chars[robot.map(|v| v as usize)] = '@';
        }

        let str = chars
            .rows()
            .map(|chars| chars.iter().collect())
            .map(|line: String| line + "\n")
            .collect::<String>();

        write!(f, "{}", str)
    }
}

impl State {
    fn get_distance_cache(&self) -> Array2D<usize> {
        let mut distances = self.cells
            .map(|_, cell| if *cell == CellType::Shelter { 0 } else { usize::MAX });

        loop {
            let mut any_changes = false;

            let any_changes_ref = &mut any_changes;
            distances = Array2D::from_fn(
                distances.width(),
                distances.height(),
                move |coords| {
                    let mut distance = distances[coords];
                    if self.cells[coords] == CellType::Crystal {
                        return distance
                    }

                    for direction in ALL_DIRECTIONS {
                        let neighbour_coords =
                            (coords.map(|v| v as isize) + Vector::from(*direction))
                                .map(|v| v as usize);

                        if let Some(&neighbour) = distances.get(neighbour_coords) {
                            if neighbour < usize::MAX && neighbour + 1 < distance {
                                distance = neighbour + 1;
                                *any_changes_ref = true;
                            }
                        }
                    }

                    distance
                }
            );

            if !any_changes {
                break
            }
        }

        distances
    }

    // find the distance each robot has to travel to reach their nearest shelter
    fn find_shelter_distances_independent(&self) -> Vec<usize> {
        let distances = self.get_distance_cache();

        self.robots
            .iter()
            .map(|robot| distances[robot.map(|v| v as usize)])
            .collect()
    }

    fn find_shelter_distance_conjoined(&self) -> Option<usize> {
        fn hash(state: &[Vector<isize, 2>]) -> isize {
            let mut sum: isize = 0;
            let mut mult: isize = 1;
            for coords in state {
                sum = sum.wrapping_add(mult.wrapping_mul(coords[0]));
                mult = mult.wrapping_mul(100);
                sum = sum.wrapping_add(mult.wrapping_mul(coords[1]));
                mult = mult.wrapping_mul(100);
            }
            sum
        }

        #[derive(Clone)]
        struct HeapEntry {
            robots: Vec<Vector<isize, 2>>,
            depth: usize,
            max_distance: usize,
        }

        impl Eq for HeapEntry {}
        impl PartialEq for HeapEntry {
            fn eq(&self, other: &Self) -> bool {
                self.depth == other.depth && self.max_distance == other.max_distance
            }
        }

        impl Ord for HeapEntry {
            fn cmp(&self, other: &Self) -> Ordering { self.partial_cmp(other).unwrap() }
        }
        impl PartialOrd for HeapEntry {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                let ord = match (self.depth + self.max_distance).cmp(&(other.depth + other.max_distance)) {
                    Ordering::Equal => self.max_distance.cmp(&other.max_distance),
                    otherwise => otherwise,
                };

                Some(ord.reverse())
            }
        }

        let distance_cache = self.get_distance_cache();
        let entry = move |robots: Vec<Vector<isize, 2>>, depth: usize| {
            let max_distance = robots
                .iter()
                .map(|coords| coords.map(|v| v as usize))
                .map(|coords| distance_cache[coords])
                .max()
                .unwrap();

            HeapEntry {
                max_distance,
                robots,
                depth,
            }
        };

        let mut visited = HashMap::<isize, usize>::default();
        let mut robots = BinaryHeap::<HeapEntry>::new();

        visited.insert(hash(&self.robots), 0);
        robots.push(entry(self.robots.clone(), 0));

        while let Some(e) = robots.pop() {
            let all_robots_are_sheltered = e.robots
                .iter()
                .map(|position| position.map(|v| v as usize))
                .all(|position| self.cells[position] == CellType::Shelter);

            if all_robots_are_sheltered {
                return Some(e.depth)
            }

            for direction in ALL_DIRECTIONS {
                let new_positions: Vec<Vector<isize, 2>> = e.robots
                    .iter()
                    .map(|position| {
                        let new_position = *position + Vector::from(*direction);
                        match self.cells.get(new_position.map(|v| v as usize)) {
                            Some(CellType::Crystal) => *position,
                            _ => new_position,
                        }
                    })
                    .collect();

                match visited.get(&hash(&new_positions)) {
                    None => {},
                    Some(&shortest_distance) => {
                        if shortest_distance <= e.depth + 1 {
                            continue
                        }
                    }
                }

                visited.insert(hash(&new_positions), e.depth + 1);
                robots.push(entry(new_positions, e.depth + 1));
            }
        }

        None // we couldn't find a solution
    }
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    Ok(input
        .split("\n\n")
        .map(State::from_str)
        .collect::<anyhow::Result<Vec<_>>>()?
        .iter()
        .map(|state| state
            .find_shelter_distances_independent()
            .iter()
            .sum::<usize>())
        .product::<usize>()
        .to_string())
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    Ok(input
        .split("\n\n")
        .map(State::from_str)
        .collect::<anyhow::Result<Vec<_>>>()?
        .iter()
        .map(|state| state
            .find_shelter_distance_conjoined()
            .iter()
            .sum::<usize>())
        .product::<usize>()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT_1: &str = "\
        ###################\n\
        #@#...#@....#@....#\n\
        #.#.#.#.###.#.#####\n\
        #...#.#.#.#.#.#...#\n\
        #.#####.#.#.#.#.#.#\n\
        #....S#...#S#...#S#\n\
        ###################\n\
    ";

    const EXAMPLE_INPUT_2: &str = "\
        #########################\n\
        #@..#.#@....#@..#.#@....#\n\
        #.###.#.#####.#.#.#####.#\n\
        #.....#.#...#.#.#.#.#...#\n\
        #####.#.#.###.###.#.#.###\n\
        #....S#....S#....S#....S#\n\
        #########################\n\
    ";

    const EXAMPLE_INPUT_3: &str = "\
        #########################\n\
        #@..#...#@....#.#@......#\n\
        #.#.#.#.#.#####.#.#.#####\n\
        #.#...#.#.#.....#.#.....#\n\
        #.#######.#.###.#.#####.#\n\
        #...#...#.#...#.#.#...#.#\n\
        #.#.#.###.###.#.#.###.#.#\n\
        #.#....S#.....#S#...#..S#\n\
        #########################\n\
    ";

    mod common {
        use super::*;

        #[test]
        fn can_parse_input() {
            let state = State::from_str(EXAMPLE_INPUT_1).unwrap();
            assert_eq!(state.cells[[0,0].into()], CellType::Crystal);
            assert_eq!(state.cells[[1,1].into()], CellType::Path);
            assert_eq!(state.cells[[1,2].into()], CellType::Path);
            assert_eq!(state.cells[[5,5].into()], CellType::Shelter);

            assert_eq!(state.to_string(), EXAMPLE_INPUT_1);

            assert_eq!(state.robots, [
                Vector::new([ 1isize, 1isize]),
                Vector::new([ 7isize, 1isize]),
                Vector::new([13isize, 1isize]),
            ]);
        }

        #[test]
        fn can_find_shelter_distances_1() {
            let state = State::from_str(EXAMPLE_INPUT_1).unwrap();
            let distances = state.find_shelter_distances_independent();

            assert_eq!(distances, [8, 8, 12]);
        }

        #[test]
        fn can_find_shelter_distance_conjoined_1() {
            let state = State::from_str(EXAMPLE_INPUT_1).unwrap();
            let distance = state.find_shelter_distance_conjoined();

            assert_eq!(distance, Some(21));
        }

        #[test]
        fn can_find_shelter_distance_conjoined_2() {
            let state = State::from_str(EXAMPLE_INPUT_2).unwrap();
            let distance = state.find_shelter_distance_conjoined();

            assert_eq!(distance, Some(16));
        }

        #[test]
        fn can_find_shelter_distance_conjoined_3() {
            let state = State::from_str(EXAMPLE_INPUT_3).unwrap();
            let distance = state.find_shelter_distance_conjoined();

            assert_eq!(distance, Some(34));
        }
    }

    mod part1 {
        use super::*;

        #[test]
        fn test1() {
            assert_eq!(part1(EXAMPLE_INPUT_1).unwrap(), "28");
        }

        #[test]
        fn test2() {
            assert_eq!(part1(EXAMPLE_INPUT_2).unwrap(), "36");
        }

        #[test]
        fn test3() {
            assert_eq!(part1(EXAMPLE_INPUT_3).unwrap(), "48");
        }

        #[test]
        fn test4() {
            let combined_input = format!("\
            {EXAMPLE_INPUT_1}\n\
            {EXAMPLE_INPUT_2}\n\
            {EXAMPLE_INPUT_3}\
            ");

            assert_eq!(part1(&combined_input).unwrap(), "48384");
        }
    }
}
