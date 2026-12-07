use std::collections::{HashMap, HashSet, LinkedList};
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

struct ConnectionMap {
    connections: HashMap<LightID, HashSet<LightID>>
}

impl ConnectionMap {
    fn build(instructions: &[Instruction]) -> Self {
        let mut connections = HashMap::<LightID, HashSet<LightID>>::new();

        for instruction in instructions {
            for connection in &instruction.connected_to {
                connections
                    .entry(*connection)
                    .or_default()
                    .insert(instruction.root_light);
            }

            connections
                .entry(instruction.root_light)
                .or_default()
                .extend(instruction.connected_to.clone());
        }

        Self { connections }
    }

    fn find_all_corners(&self) -> Vec<LightID> {
        self.connections
            .iter()
            .filter(|(_, connected_to)| connected_to.len() == 2)
            .map(|(light, _)| *light)
            .collect()
    }

    fn find_all_distances_from(&self, from_light: LightID) -> HashMap<LightID, usize> {
        let mut distances = HashMap::<LightID, usize>::new();
        let mut next_nodes = LinkedList::<(LightID, usize)>::new();
        next_nodes.push_back((from_light, 0));

        while let Some((light, distance)) = next_nodes.pop_front() {
            if distances.contains_key(&light) {
                continue;
            }

            distances.insert(light, distance);

            for connected_to in &self.connections[&light] {
                next_nodes.push_back((*connected_to, distance + 1));
            }
        }

        distances
    }
}

#[derive(Debug, Clone)]
struct Map {
    side_length: usize,
    lights: Vec<LightID>,
}

#[derive(Debug, Error)]
enum MapDeriveError {
    #[error("Non-square number of lights: {0}")]
    NonSquare(usize),
    #[error("Found the same index for two lights: {0} and {1}")]
    SameIndex(LightID, LightID),
}

impl Map {
    pub fn derive(connection_map: &ConnectionMap) -> Result<Self, MapDeriveError> {
        let num_lights = connection_map.connections.keys().len();
        let side_length = num_lights.isqrt();

        if side_length * side_length != num_lights {
            Err(MapDeriveError::NonSquare(num_lights))?;
        }

        let mut lights = vec![LightID::MAX; num_lights];

        let corners = connection_map.find_all_corners();

        // corner1 is assumed to be located at (0,0)
        let corner1 = corners[0];
        let distances1 = connection_map.find_all_distances_from(corner1);

        // corner2 is assumed to be located at (sidelength, 0)
        let corner2 =
            if distances1[&corners[1]] == side_length - 1 {
                corners[1]
            } else {
                corners[2]
            };

        assert_eq!(distances1[&corner2], side_length - 1);
        let distances2 = connection_map.find_all_distances_from(corner2);

        for light in connection_map.connections.keys().copied() {
            let distance1 = distances1[&light];
            let distance2 = distances2[&light];

            // distance1 = y + x
            // distance2 = y + sidelength - 1 - x
            // y = distance1 - x
            // y = distance2 - sidelength + 1 + x
            // distance1 - x = distance2 - sidelength + 1 + x
            // distance1 = distance2 - sidelength + 1 + 2 * x
            // 2 * x = distance1 - distance2 + sidelength - 1
            // x = (distance1 - distance2 + sidelength - 1) / 2
            // y = distance1 - x
            // y = distance1 - (distance1 - distance2 + sidelength - 1) / 2

            let x = (distance1 + side_length - (distance2 + 1)) / 2;
            let y = distance1 - x;

            let index = x + y * side_length;

            let cell = &mut lights[index];
            if *cell != LightID::MAX {
                Err(MapDeriveError::SameIndex(light, *cell))?;
            }

            *cell = light;
        }

        Ok(Self { side_length, lights })
    }

    #[allow(unused)]
    pub fn get_light(&self, coords: (usize, usize)) -> Option<LightID> {
        let index = coords.0 + self.side_length * coords.1;
        self.lights.get(index).copied()
    }

    pub fn get_light_coords(&self, light: LightID) -> Option<(usize, usize)> {
        let index = self.lights.iter().position(|&x| x == light)?;
        let x = index % self.side_length;
        let y = index / self.side_length;

        Some((x, y))
    }

    pub fn flip_horizontal(&self) -> Self {
        let mut lights = self.lights.clone();

        for row in 0..self.side_length {
            for col in 0..self.side_length {
                let index_from = col + row * self.side_length;
                let index_to = (self.side_length - col - 1) + row * self.side_length;
                lights[index_to] = self.lights[index_from];
            }
        }

        Self { side_length: self.side_length, lights }
    }

    pub fn flip_vertical(&self) -> Self {
        let mut lights = self.lights.clone();

        for row in 0..self.side_length {
            for col in 0..self.side_length {
                let index_from = col + row * self.side_length;
                let index_to = col + (self.side_length - row - 1) * self.side_length;
                lights[index_to] = self.lights[index_from];
            }
        }

        Self { side_length: self.side_length, lights }
    }

    #[allow(unused)]
    pub fn rotate_left(&self) -> Self {
        let mut lights = self.lights.clone();

        for row in 0..self.side_length {
            for col in 0..self.side_length {
                let index_from = col + row * self.side_length;
                let index_to = (self.side_length - row - 1) + col * self.side_length;
                lights[index_to] = self.lights[index_from];
            }
        }

        Self { side_length: self.side_length, lights }
    }

    pub fn rotate_right(&self) -> Self {
        let mut lights = self.lights.clone();

        for row in 0..self.side_length {
            for col in 0..self.side_length {
                let index_from = col + row * self.side_length;
                let index_to = row + (self.side_length - col - 1) * self.side_length;
                lights[index_to] = self.lights[index_from];
            }
        }

        Self { side_length: self.side_length, lights }
    }

    pub fn fit_to_constraints(&mut self, constraints: &[(isize, isize); 3]) -> anyhow::Result<(Self, (isize, isize))> {
        let rotate0 = self.clone();
        let rotate1 = rotate0.rotate_right();
        let rotate2 = rotate1.rotate_right();
        let rotate3 = rotate2.rotate_right();

        // lazy evaluations for every transformation of self
        let transformations: &[&dyn Fn() -> Self] = &[
            &|| { rotate0.clone() },
            &|| { rotate0.flip_vertical() },
            &|| { rotate0.flip_horizontal() },
            &|| { rotate0.flip_vertical().flip_horizontal() },
            &|| { rotate1.clone() },
            &|| { rotate1.flip_vertical() },
            &|| { rotate1.flip_horizontal() },
            &|| { rotate1.flip_vertical().flip_horizontal() },
            &|| { rotate2.clone() },
            &|| { rotate2.flip_vertical() },
            &|| { rotate2.flip_horizontal() },
            &|| { rotate2.flip_vertical().flip_horizontal() },
            &|| { rotate3.clone() },
            &|| { rotate3.flip_vertical() },
            &|| { rotate3.flip_horizontal() },
            &|| { rotate3.flip_vertical().flip_horizontal() },
        ];

        for transformation in transformations {
            let transformation = transformation();

            let current_coords_1 = transformation.get_light_coords(1)
                .context("Couldn't find light 1")?;

            let current_coords_2 = transformation.get_light_coords(2)
                .context("Couldn't find light 2")?;

            let current_coords_3 = transformation.get_light_coords(3)
                .context("Couldn't find light 3")?;

            let offset = (
                constraints[0].0 - current_coords_1.0 as isize,
                constraints[0].1 - current_coords_1.1 as isize,
            );

            let expected_coords_2 = (
                (constraints[1].0 - offset.0) as usize,
                (constraints[1].1 - offset.1) as usize,
            );

            let expected_coords_3 = (
                (constraints[2].0 - offset.0) as usize,
                (constraints[2].1 - offset.1) as usize,
            );

            if current_coords_2 != expected_coords_2 || current_coords_3 != expected_coords_3 {
                continue
            }

            return Ok((transformation, offset));
        }

        Err(anyhow!("Couldn't find a transformation to fit the constraints"))
    }
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    let instructions = parse_instructions(input)?;
    let connection_map = ConnectionMap::build(&instructions);

    let distances_from_corners = connection_map.find_all_corners().iter()
        .map(|corner| connection_map.find_all_distances_from(*corner))
        .collect::<Vec<_>>();

    for light in connection_map.connections.keys() {
        if distances_from_corners[0][light] != distances_from_corners[1][light] { continue }
        if distances_from_corners[1][light] != distances_from_corners[2][light] { continue }
        if distances_from_corners[2][light] != distances_from_corners[3][light] { continue }

        return Ok(light.to_string());
    }

    Err(anyhow!("No solution found"))
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    let instructions = parse_instructions(input)?;
    let connection_map = ConnectionMap::build(&instructions);
    let mut map = Map::derive(&connection_map)?;

    let (new_map, offset) = map.fit_to_constraints(&[(47, 30), (29, 59), (56, 35)])?;

    let coords = new_map.get_light_coords(2026)
        .context("Couldn't find light 2026")?;

    Ok(format!("{},{}", coords.0 as isize + offset.0, coords.1 as isize + offset.1))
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
        fn can_find_corner() -> anyhow::Result<()> {
            let connection_map = ConnectionMap::build(&parse_instructions(EXAMPLE_INPUT)?);
            let corners = connection_map.find_all_corners();

            assert!(corners.contains(&4));
            assert!(corners.contains(&2));
            assert!(corners.contains(&3));
            assert!(corners.contains(&7));

            Ok(())
        }

        #[test]
        fn can_get_distances() -> anyhow::Result<()> {
            let connection_map = ConnectionMap::build(&parse_instructions(EXAMPLE_INPUT)?);
            let distances = connection_map.find_all_distances_from(4);

            assert_eq!(distances, HashMap::from([
                (1,1),
                (2,2),
                (3,2),
                (4,0),
                (5,3),
                (6,2),
                (7,4),
                (8,3),
                (9,1),
            ]));

            Ok(())
        }

        #[test]
        fn can_derive_light_map() -> anyhow::Result<()> {
            let connection_map = ConnectionMap::build(&parse_instructions(EXAMPLE_INPUT)?);
            let map = Map::derive(&connection_map)?;

            let corner1 = map.get_light((0, 0)).context("Map is empty")?;
            let corner2 = map.get_light((2, 0)).context("Map is empty")?;

            let expected = match (corner1, corner2) {
                (4, 2) => vec![4, 9, 2, 1, 6, 5, 3, 8, 7],
                (2, 4) => vec![2, 9, 4, 5, 6, 1, 7, 8, 3],
                (4, 3) => vec![4, 1, 3, 9, 6, 8, 2, 5, 7],
                (3, 4) => vec![3, 1, 4, 8, 6, 9, 7, 5, 2],
                (2, 7) => vec![2, 5, 7, 9, 6, 8, 4, 1, 3],
                (7, 2) => vec![7, 5, 2, 9, 6, 9, 3, 1, 4],
                (3, 7) => vec![3, 8, 7, 1, 6, 5, 4, 9, 2],
                (7, 3) => vec![7, 8, 3, 5, 6, 1, 2, 9, 4],
                other => Err(anyhow!("Failed to parse map correctly, expected 2, 3, 4, or 7 in the top corner, found: {other:?}"))?,
            };

            assert_eq!(map.lights, expected);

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

        #[test]
        fn test1() -> anyhow::Result<()> {
            let connection_map = ConnectionMap::build(&parse_instructions(EXAMPLE_INPUT)?);
            let mut map = Map::derive(&connection_map)?;

            let (new_map, offset) = map.fit_to_constraints(&[
                (11, 20),
                (10, 22),
                (12, 20),
            ])?;

            let light_coords = new_map.get_light_coords(7).context("Couldn't find light 7")?;
            let offset_light_coords = (light_coords.0 as isize + offset.0, light_coords.1 as isize + offset.1);

            assert_eq!(offset_light_coords, (12, 22));

            Ok(())
        }

        #[test]
        fn test2() -> anyhow::Result<()> {
            let connection_map = ConnectionMap::build(&parse_instructions(EXAMPLE_INPUT)?);
            let mut map = Map::derive(&connection_map)?;

            let (new_map, offset) = map.fit_to_constraints(&[
                (0, 1),
                (2, 0),
                (0, 2),
            ])?;

            assert_eq!(new_map.lights, &[4, 9, 2, 1, 6, 5, 3, 8, 7]);
            assert_eq!(offset, (0, 0));

            Ok(())
        }
    }
}