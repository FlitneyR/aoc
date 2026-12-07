use std::collections::{HashMap, HashSet};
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

type ConnectionMap = HashMap<LightID, HashSet<LightID>>;

fn build_connection_map(instructions: &[Instruction]) -> ConnectionMap {
    let mut all_connections = ConnectionMap::new();

    for instruction in instructions {
        for connection in &instruction.connected_to {
            all_connections
                .entry(*connection)
                .or_default()
                .insert(instruction.root_light);
        }

        all_connections
            .entry(instruction.root_light)
            .or_default()
            .extend(instruction.connected_to.clone());
    }

    all_connections
}

fn find_all_corners(connection_map: &ConnectionMap) -> Vec<LightID> {
    connection_map
        .iter()
        .filter(|(_, connected_to)| connected_to.len() == 2)
        .map(|(light, _)| *light)
        .collect()
}

struct ShortestDistanceCache {
    num_lights: usize,
    distances: Vec<usize>,
}

impl ShortestDistanceCache {
    pub fn new(connection_map: &ConnectionMap) -> Self {
        let num_lights = *connection_map.keys().max().unwrap_or(&0) + 1;
        let distances = vec![usize::MAX; num_lights * num_lights];

        let mut result = Self { num_lights, distances };

        for (light, connected_to) in connection_map {
            for connected_light in connected_to {
                *result.get_distance_mut(*light, *connected_light) = 1;
            }
        }

        for index in 0..num_lights {
            *result.get_distance_mut(index, index) = 0;
        }

        result.calculate();

        result
    }

    pub fn get_all_distances_from(&self, light_id: LightID) -> &[usize] {
        &self.distances[self.num_lights * light_id..self.num_lights * (light_id + 1)]
    }

    fn calculate(&mut self) {
        for via in 0..self.num_lights {
            for from in 0..self.num_lights - 1 {
                for to in from + 1..self.num_lights {
                    if via == from || via == to { continue }

                    let distance_from = self.get_distance(from, via);
                    let distance_to = self.get_distance(via, to);

                    if let Some(new_distance) = usize::checked_add(distance_from, distance_to) {
                        if new_distance < self.get_distance(from, to) {
                            *self.get_distance_mut(from, to) = new_distance;
                            *self.get_distance_mut(to, from) = new_distance;
                        }
                    }
                }
            }
        }
    }

    pub fn get_distance(&self, from: usize, to: usize) -> usize {
        self.distances[to + from * self.num_lights]
    }

    fn get_distance_mut(&mut self, from: usize, to: usize) -> &mut usize {
        &mut self.distances[to + from * self.num_lights]
    }
}

pub fn part1(input: &str) -> anyhow::Result<usize> {
pub fn part1(input: &str) -> anyhow::Result<String> {
    let instructions = parse_instructions(input)?;
    let connection_map = build_connection_map(&instructions);
    let distance_cache = ShortestDistanceCache::new(&connection_map);

    let distances_from_corners = find_all_corners(&connection_map).iter()
        .map(|corner| distance_cache.get_all_distances_from(*corner))
        .collect::<Vec<_>>();

    for light in 1..distances_from_corners[0].len() {
        if distances_from_corners[0][light] != distances_from_corners[1][light] { continue }
        if distances_from_corners[1][light] != distances_from_corners[2][light] { continue }
        if distances_from_corners[2][light] != distances_from_corners[3][light] { continue }

        return Ok(light);
    }

    Err(anyhow!("No solution found"))
}

pub fn part2(input: &str) -> anyhow::Result<usize> {
    Err(anyhow!("Not yet implemented!"))
pub fn part2(input: &str) -> anyhow::Result<String> {
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &'static str = "\
        7-8\n\
        6-9,8\n\
        1-4,6\n\
        5-7,6,2\n\
        9-2,4\n\
        3-1\n\
        8-3\n\
    ";

    mod instructions {
        use super::*;

        #[test]
        fn can_parse_instructions() -> anyhow::Result<()> {
            let instructions = parse_instructions(EXAMPLE_INPUT)?;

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

        #[test]
        fn can_build_connection_map() -> anyhow::Result<()> {
            let connection_map = build_connection_map(&parse_instructions(EXAMPLE_INPUT)?);

            assert_eq!(
                connection_map,
                HashMap::from([
                    (1, HashSet::from_iter([3, 6, 4])),
                    (2, HashSet::from_iter([5, 9])),
                    (3, HashSet::from_iter([1, 8])),
                    (4, HashSet::from_iter([1, 9])),
                    (5, HashSet::from_iter([2, 6, 7])),
                    (6, HashSet::from_iter([1, 5, 8, 9])),
                    (7, HashSet::from_iter([5, 8])),
                    (8, HashSet::from_iter([3, 6, 7])),
                    (9, HashSet::from_iter([2, 4, 6])),
                ])
            );

            Ok(())
        }

        #[test]
        fn can_find_corner() -> anyhow::Result<()> {
            let connection_map = build_connection_map(&parse_instructions(EXAMPLE_INPUT)?);
            let corners = find_all_corners(&connection_map);

            assert!(corners.contains(&4));
            assert!(corners.contains(&2));
            assert!(corners.contains(&3));
            assert!(corners.contains(&7));

            Ok(())
        }

        #[test]
        fn can_get_distances() -> anyhow::Result<()> {
            let connection_map = build_connection_map(&parse_instructions(EXAMPLE_INPUT)?);
            let distance_cache = ShortestDistanceCache::new(&connection_map);
            let distances = distance_cache.get_all_distances_from(4);

            assert_eq!(distances, &[
                usize::MAX,
                1,
                2,
                2,
                0,
                3,
                2,
                4,
                3,
                1,
            ]);

            Ok(())
        }
    }

    mod part1 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            let result = part1(EXAMPLE_INPUT)?;
            assert_eq!(result, "6");
            Ok(())
        }
    }

    mod part2 {
        use super::*;
    }
}