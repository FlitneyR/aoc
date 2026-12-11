use std::collections::HashMap;
use std::str::FromStr;
use anyhow::{anyhow, Context};
use crate::common::Vector;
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
        if let Some(captures) = regex::regex!(r"([A-Z]+) is at ([0-9]+),([0-9]+)").captures(s) {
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

pub fn part2(_input: &str) -> anyhow::Result<String> {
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
