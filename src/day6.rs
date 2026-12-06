use std::str::FromStr;
use anyhow::{anyhow, Context};
use thiserror::Error;
use crate::declare_day;

declare_day!(6);

type LightID = usize;

#[derive(Debug, Clone, PartialEq)]
struct Instruction {
    root_light: LightID,
    connected_to: Vec<LightID>,
}

#[derive(Debug, Error)]
enum InstructionParseError {
    #[error("Malformed instruction: {0}")]
    Malformed(String),
    #[error(transparent)]
    Unexpected(#[from] anyhow::Error),
}

impl FromStr for Instruction {
    type Err = InstructionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let captures = regex::regex!(r"([0-9]+)-(([0-9]+,)*[0-9]+)")
            .captures(s)
            .context(anyhow!(InstructionParseError::Malformed(s.to_string())))?;

        let root_light = captures
            .get(1).unwrap().as_str().parse()
            .context("Invalid light ID")?;

        let connected_to = captures
            .get(2).unwrap().as_str()
            .split(',')
            .map(|s| s.parse().context("Invalid light ID"))
            .collect::<Result<Vec<LightID>, _>>()?;

        Ok(Self {
            root_light,
            connected_to,
        })
    }
}

fn parse_instructions(input: &str) -> Result<Vec<Instruction>, InstructionParseError> {
    input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()
}

pub fn part1(input: &str) -> anyhow::Result<usize> {
    let instructions = parse_instructions(input)?;

    Err(anyhow!("Not yet implemented!"))
}

pub fn part2(input: &str) -> anyhow::Result<usize> {
    Err(anyhow!("Not yet implemented!"))
}

#[cfg(test)]
mod tests {
    use super::*;

    mod instructions {
        use super::*;

        #[test]
        fn can_parse_instructions() -> anyhow::Result<()> {
            let instructions = parse_instructions("\
                7-8\n\
                6-9,8\n\
                1-4,6\n\
                5-7,6,2\n\
                9-2,4\n\
                3-1\n\
                8-3\n\
            ")?;

            assert_eq!(
                instructions,
                vec![
                    Instruction { root_light: 7, connected_to: vec![8] },
                    Instruction { root_light: 6, connected_to: vec![9, 8] },
                    Instruction { root_light: 1, connected_to: vec![4, 6] },
                    Instruction { root_light: 5, connected_to: vec![7, 6, 2] },
                    Instruction { root_light: 9, connected_to: vec![2, 4] },
                    Instruction { root_light: 3, connected_to: vec![1] },
                    Instruction { root_light: 8, connected_to: vec![3] },
                ]
            );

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