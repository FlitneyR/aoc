use anyhow::anyhow;

pub const INDEX: usize = 2;

#[derive(Debug, Copy, Clone, Default)]
enum Waypoint {
    #[default]
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

const ALL_WAYPOINTS: &[Waypoint] = &[
    Waypoint::Red,
    Waypoint::Orange,
    Waypoint::Yellow,
    Waypoint::Green,
    Waypoint::Blue,
    Waypoint::Violet
];

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(anyhow!("Unknown waypoint: {}", value)),
        }
    }
}

impl TryFrom<usize> for Waypoint {
    type Error = anyhow::Error;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value > ALL_WAYPOINTS.len() {
            return Err(anyhow!("Invalid waypoint index: {value}"))
        }

        Ok(ALL_WAYPOINTS[value])
    }
}

impl Waypoint {
    fn distance_to(&self, other: &Self) -> usize {
        let current_index = *self as usize;
        let mut other_index = *other as usize;

        if current_index >= other_index {
            other_index += 6;
        }

        other_index - current_index
    }
}

pub fn part1(data: &String) -> anyhow::Result<usize> {
    let mut total_distance = 0usize;
    let mut current_waypoint = Waypoint::default();

    for instruction in data.lines().next().ok_or(anyhow!("No program provided"))?.chars() {
        let next_waypoint = Waypoint::try_from(instruction)?;
        total_distance += current_waypoint.distance_to(&next_waypoint);
        current_waypoint = next_waypoint;
    }

    Ok(total_distance)
}

pub fn part2(data: &String) -> anyhow::Result<usize> {
    let mut total_distance = 0usize;
    let mut current_waypoint = Waypoint::default();
    let mut instruction_counts = [0usize; ALL_WAYPOINTS.len()];

    for instruction in data.lines().next().ok_or(anyhow!("No program provided"))?.chars() {
        let instruction = Waypoint::try_from(instruction)?;
        instruction_counts[instruction as usize] += 1;
    }

    loop {
        let best_instruction = instruction_counts.iter()
            .enumerate()
            .filter(|(_, count)| **count > 0)
            .map(|(index, _)| Waypoint::try_from(index).unwrap())
            .max_by_key(|waypoint| current_waypoint.distance_to(&waypoint));

        if best_instruction.is_none() {
            break
        }

        let best_instruction = best_instruction.unwrap();

        total_distance += current_waypoint.distance_to(&best_instruction);
        current_waypoint = best_instruction;
        instruction_counts[best_instruction as usize] -= 1;
    }

    Ok(total_distance)
}
