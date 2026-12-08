use std::collections::HashMap;
use std::rc::Rc;
use std::str::FromStr;
use anyhow::anyhow;
use thiserror::Error;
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
        coords: (isize, isize),
    },
    Relative {
        offset: (isize, isize),
        relative_to: String,
    },
    Between {
        between: (String, String),
    },
    // opposite of between
    // if A is between B and C
    // then C is double distance from A to B
    // and B is double distance from C to A
    DoubleDistance {
        from: (String, String),
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(captures) = regex::regex!(r"([A-Z]+) is at ([0-9]+),([0-9]+)").captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let x_coord = captures.get(2).unwrap().as_str().parse::<isize>()?;
            let y_coord = captures.get(3).unwrap().as_str().parse::<isize>()?;

            return Ok(Self { name, location: Location::Absolute { coords: (x_coord, y_coord) } });
        }

        if let Some(captures) = regex::regex!(r"([A-Z]+) is \+?(-?[0-9]+),\+?(-?[0-9]+) from ([A-Z]+)").captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let x_offset = captures.get(2).unwrap().as_str().parse::<isize>()?;
            let y_offset = captures.get(3).unwrap().as_str().parse::<isize>()?;
            let relative_to = captures.get(4).unwrap().as_str().to_string();

            return Ok(Self { name, location: Location::Relative { offset: (x_offset, y_offset), relative_to } });
        }

        if let Some(captures) = regex::regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let between_1 = captures.get(2).unwrap().as_str().to_string();
            let between_2 = captures.get(3).unwrap().as_str().to_string();

            return Ok(Self { name, location: Location::Between { between: (between_1, between_2) } });
        }

        Err(anyhow!("Malformed location: {}", s))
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
            let instructions = TEST_INPUT
                .lines()
                .map(Instruction::from_str)
                .collect::<Result<Vec<_>, _>>()?;

            assert_eq!(&instructions, &[
                Instruction { name: "A".into(),      location: Location::Absolute { coords: (10606,13707) } },
                Instruction { name: "B".into(),      location: Location::Relative { offset: (17,-161), relative_to: "A".into() } },
                Instruction { name: "C".into(),      location: Location::Relative { offset: (-91,60), relative_to: "D".into() } },
                Instruction { name: "E".into(),      location: Location::Absolute { coords: (10379,13888) } },
                Instruction { name: "G".into(),      location: Location::Relative { offset: (0,-0), relative_to: "H".into() } },
                Instruction { name: "SHOVEL".into(), location: Location::Between  { between: ("F".into(), "C".into()) } },
                Instruction { name: "F".into(),      location: Location::Absolute { coords: (9960,13817) } },
                Instruction { name: "D".into(),      location: Location::Between  { between: ("E".into(), "B".into()) } },
            ]);

            Ok(())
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
