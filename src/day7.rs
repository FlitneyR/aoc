use std::collections::HashMap;
use std::str::FromStr;
use anyhow::{anyhow, Context};
use crate::common::{Array2D, Vector};
use crate::declare_day;

declare_day!(7);

#[derive(Debug, Clone, PartialEq)]
struct Instruction {
    name: String,
    location: Location,
}

#[derive(Debug, Clone, PartialEq)]
enum Location {
    Absolute {
        coords: Vector<isize, 2>,
    },
    Relative {
        offset: Vector<isize, 2>,
        relative_to: String,
    },
    Between {
        between: Vector<String, 2>,
    },
}

impl FromStr for Instruction {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(captures) = regex::regex!(r"([A-Z]+) is at (-?[0-9]+),(-?[0-9]+)").captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let x = captures.get(2).unwrap().as_str().parse::<isize>()?;
            let y = captures.get(3).unwrap().as_str().parse::<isize>()?;

            return Ok(Self { name, location: Location::Absolute { coords: [x, y].into() } });
        }

        if let Some(captures) = regex::regex!(r"([A-Z]+) is \+?(-?[0-9]+),\+?(-?[0-9]+) from ([A-Z]+)").captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let x = captures.get(2).unwrap().as_str().parse::<isize>()?;
            let y = captures.get(3).unwrap().as_str().parse::<isize>()?;
            let relative_to = captures.get(4).unwrap().as_str().to_string();

            return Ok(Self { name, location: Location::Relative { offset: [x, y].into(), relative_to } });
        }

        if let Some(captures) = regex::regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let a = captures.get(2).unwrap().as_str().to_string();
            let b = captures.get(3).unwrap().as_str().to_string();

            return Ok(Self { name, location: Location::Between { between: [a, b].into() } });
        }

        Err(anyhow!("Malformed location: {}", s))
    }
}

type LocationLookup = HashMap<String, Location>;

fn resolve_location(location_lookup: &LocationLookup, target: &str) -> anyhow::Result<Vector<isize, 2>> {
    let location = location_lookup
        .get(target)
        .context(format!("Location not defined: {target}"))?;

    Ok(match location {
        Location::Absolute { coords } => { *coords },
        Location::Relative { relative_to, offset } => {
            resolve_location(location_lookup, relative_to)? + *offset
        },
        Location::Between { between } => {
            (resolve_location(location_lookup, &between[0])? +
                resolve_location(location_lookup, &between[1])?) /
                [2, 2].into()
        }
    })
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    let instructions = input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    let location_lookup: LocationLookup = instructions
        .into_iter()
        .map(|instruction| (instruction.name, instruction.location))
        .collect();

    let coords = resolve_location(&location_lookup, "SHOVEL")?;
    Ok(format!("{},{}", coords[0], coords[1]))
}

struct Matrix {
    name_to_index: HashMap<String, usize>,
    cells: Array2D<isize>,
}

impl Matrix {
    fn new(instructions: &[Instruction]) -> Self {
        let mut next_name_index = 0;
        let mut name_to_index = HashMap::<String, usize>::new();
        let mut get_next_name_index = || {
            let result = next_name_index;
            next_name_index += 1;
            result
        };

        for instruction in instructions.iter() {
            name_to_index
                .entry(instruction.name.clone())
                .or_insert_with(&mut get_next_name_index);

            match &instruction.location {
                Location::Relative { relative_to, .. } => {
                    name_to_index
                        .entry(relative_to.clone())
                        .or_insert_with(&mut get_next_name_index);
                },
                Location::Between { between } => {
                    name_to_index
                        .entry(between[0].clone())
                        .or_insert_with(&mut get_next_name_index);

                    name_to_index
                        .entry(between[1].clone())
                        .or_insert_with(&mut get_next_name_index);
                }
                _ => {}
            }
        }

        let num_locations = name_to_index.len();
        let cells = Array2D::new(num_locations + 2, num_locations);

        let mut result = Self {
            name_to_index,
            cells
        };

        result.populate(&instructions);

        result
    }

    fn get_name_index(&mut self, name: &String) -> usize {
        *self.name_to_index.get(name).unwrap()
    }

    fn populate(&mut self, instructions: &[Instruction]) {
        let num_locations = self.name_to_index.len();

        for (equation, instruction) in instructions.iter().enumerate() {
            let lhs = self.get_name_index(&instruction.name);

            use Location::*;
            match &instruction.location {
                Absolute { coords } => {
                    self.cells[[lhs, equation].into()] = 1;
                    self.cells[[num_locations + 0, equation].into()] = coords[0];
                    self.cells[[num_locations + 1, equation].into()] = coords[1];
                }
                Relative { relative_to, offset } => {
                    self.cells[[lhs, equation].into()] = 1;

                    let rhs = self.get_name_index(&relative_to);
                    self.cells[[rhs, equation].into()] = -1;

                    self.cells[[num_locations + 0, equation].into()] = offset[0];
                    self.cells[[num_locations + 1, equation].into()] = offset[1];
                }
                Between { between } => {
                    self.cells[[lhs, equation].into()] = 2;

                    let a = self.get_name_index(&between[0]);
                    self.cells[[a, equation].into()] = -1;

                    let b = self.get_name_index(&between[1]);
                    self.cells[[b, equation].into()] = -1;
                }
            }
        }
    }

    fn multiply_row(&mut self, row: usize, multiplier: isize) {
        for col in 0..self.cells.width() {
            self.cells[[col, row].into()] *= multiplier;
        }
    }

    fn eliminate(&mut self) -> anyhow::Result<()> {
        for row in 0 .. self.cells.height() - 1 {
            let mut col = row;
            while col < self.cells.height() {
                // find the best row below to swap with this one
                let best_row_below = match (row .. self.cells.height())
                    .map(|row| (row, self.cells[[col, row].into()]))
                    .filter(|&(_, value)| value != 0)
                    .min_by_key(|(_, value)| value.abs())
                {
                    Some((row, _)) => row,
                    None => { col += 1; continue },
                };

                // swap the rows (if they're not already in the right order
                if best_row_below != row {
                    self.cells.swap_rows(row, best_row_below);
                }

                break;
            }

            if col >= self.cells.height() { continue }

            let cell = self.cells[[row, col].into()];
            if cell == 0 { continue }

            for col in 0..col {
                assert_eq!(self.cells[[col, row].into()], 0, "expected {col} to be the left-most non-zero value");
            }

            // make this column all zeros
            for row_under in row + 1 .. self.cells.height() {
                let cell_under = self.cells[[col, row_under].into()];
                assert_eq!(cell_under % cell, 0, "expected cell below to be divisible by cell above");
                let multiplier = cell_under / cell;

                for col in col .. self.cells.width() {
                    self.cells[[col, row_under].into()] -= self.cells[[col, row].into()] * multiplier;
                }
            }
        }

        Ok(())
    }

    fn get_value_by_name(&self, name: &str) -> Option<Vector<isize, 2>> {
        let index = *self.name_to_index.get(name)?;
        self.get_value_by_index(index)
    }

    fn get_value_by_index(&self, index: usize) -> Option<Vector<isize, 2>> {
        if index > self.cells.height() { None? }

        let col = index;
        let mut row = index;
        while self.cells[[col, row].into()] == 0 {
            if row == 0 { return None; }
            row -= 1;
        }

        let divisor = self.cells[[col, row].into()];
        if divisor == 0 { None? }

        let mut sum = [0, 0].into();
        for col in col + 1 .. self.cells.height() {
            let multiplier = self.cells[[col, row].into()];
            if multiplier == 0 { continue }
            sum += self.get_value_by_index(col)? * [multiplier, multiplier].into();
        }

        let rhs = Vector::from([
            self.cells[[self.cells.height() + 0, row].into()],
            self.cells[[self.cells.height() + 1, row].into()]
        ]);

        Some((rhs - sum) / [divisor, divisor].into())
    }
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    let instructions = input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    let mut matrix = Matrix::new(&instructions);
    matrix.eliminate()?;

    let location = matrix.get_value_by_name("X")
        .context("Couldn't solve for X")?;

    Ok(format!("{},{}", location[0], location[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
        A is at 10606,13707\n\
        B is +17,-161 from A\n\
        C is -91,+60 from D\n\
        E is at 10379,13888\n\
        G is +0,-0 from H\n\
        SHOVEL is between F and C\n\
        F is at 9960,13817\n\
        D is between E and B\n\
    ";

    const TEST_INPUT_2: &str = "\
        A is at 3,2\n\
        B is +1,+1 from A\n\
        C is between B and X\n\
        C is +0,+1 from A\n\
    ";

    // A = (3,2)
    // B = (4,3)
    // C = (3,3)
    // X = (2,3)

    mod common {
        use super::*;

        #[test]
        fn can_parse_locations() -> anyhow::Result<()> {
            use Location::*;

            let instructions = TEST_INPUT
                .lines()
                .map(Instruction::from_str)
                .collect::<Result<Vec<_>, _>>()?;

            assert_eq!(&instructions, &[
                Instruction { name: "A".into(),      location: Absolute { coords: [10606,13707].into() } },
                Instruction { name: "B".into(),      location: Relative { offset: [17,-161].into(), relative_to: "A".into() } },
                Instruction { name: "C".into(),      location: Relative { offset: [-91,60].into(), relative_to: "D".into() } },
                Instruction { name: "E".into(),      location: Absolute { coords: [10379,13888].into() } },
                Instruction { name: "G".into(),      location: Relative { offset: [0,-0].into(), relative_to: "H".into() } },
                Instruction { name: "SHOVEL".into(), location: Between  { between: ["F".into(), "C".into()].into() } },
                Instruction { name: "F".into(),      location: Absolute { coords: [9960,13817].into() } },
                Instruction { name: "D".into(),      location: Between  { between: ["E".into(), "B".into()].into() } },
            ]);

            Ok(())
        }

        #[test]
        fn can_build_matrix() -> anyhow::Result<()> {
            let instructions = TEST_INPUT_2
                .lines()
                .map(Instruction::from_str)
                .collect::<Result<Vec<_>, _>>()?;

            let matrix = Matrix::new(&instructions);
            let rows = matrix.cells.rows();

            let expected_rows = [
                [ 1,  0,  0,  0,   3, 2],
                [-1,  1,  0,  0,   1, 1],
                [ 0, -1,  2, -1,   0, 0],
                [-1,  0,  1,  0,   0, 1],
            ];

            for (actual, expected) in rows.zip(expected_rows.iter()) {
                assert_eq!(actual, expected);
            }

            Ok(())
        }

        #[test]
        fn can_eliminate() -> anyhow::Result<()> {
            let matrix = TEST_INPUT_2
                .lines()
                .map(Instruction::from_str)
                .collect::<Result<Vec<_>, _>>()?;

            let mut matrix = Matrix::new(&matrix);
            matrix.eliminate()?;

            let rows = matrix.cells.rows();

            let expected_rows = [
                [ 1,  0,  0,  0,    3,  2],
                [ 0,  1,  0,  0,    4,  3],
                [ 0,  0,  1,  0,    3,  3],
                [ 0,  0,  0, -1,   -2, -3],
            ];

            for (actual, expected) in rows.zip(expected_rows.iter()) {
                assert_eq!(actual, expected);
            }

            Ok(())
        }

        #[test]
        fn can_solve() -> anyhow::Result<()> {
            let instructions = TEST_INPUT
                .lines()
                .map(Instruction::from_str)
                .collect::<Result<Vec<_>, _>>()?;

            let mut matrix = Matrix::new(&instructions);

            matrix.eliminate()?;

            let solution = matrix.get_value_by_name("SHOVEL").unwrap();
            assert_eq!(solution, [10185,13797].into());

            Ok(())
        }

        #[test]
        fn debug() {
            let instructions = TEST_INPUT
                .lines()
                .map(Instruction::from_str)
                .collect::<Result<Vec<_>, _>>()
                .unwrap();

            let matrix = Matrix::new(&instructions);

            for row in matrix.cells.rows() {
                println!("{:?}", row);
            }

            panic!()
        }
    }

    mod part1 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            let result = part1(TEST_INPUT)?;
            assert_eq!(result, "10185,13797");
            Ok(())
        }
    }

    mod part2 {
        use super::*;

        #[test]
        fn test2() -> anyhow::Result<()> {
            let result = part2(TEST_INPUT_2)?;
            assert_eq!(result, "2,3");
            Ok(())
        }
    }
}
