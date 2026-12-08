use std::str::FromStr;
use anyhow::{anyhow, Context};
use thiserror::Error;
use crate::declare_day;

declare_day!(8);

#[derive(Debug)]
struct Instructions {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for Instructions {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let captures = regex::regex!("\
            Seed: ([a-z]+)\n\
            Password start: ([0-9]+)\n\
            Password length: ([0-9]+)\n\
        ").captures(s).context(format!("Malformed instructions: {s}"))?;

        let seed = captures.get(1).unwrap().as_str().to_owned();
        let start = captures.get(2).unwrap().as_str().parse::<usize>()?;
        let length = captures.get(3).unwrap().as_str().parse::<usize>()?;
        Ok(Instructions { seed, start, length })
    }
}

// total length after N steps:
// 0: seed.len()                     = seed.len() + 0
// 1: seed.len() + 1                 = seed.len() + 1
// 2: seed.len() + 1 + 2             = seed.len() + 3
// 3: seed.len() + 1 + 2 + 3         = seed.len() + 6
// 4: seed.len() + 1 + 2 + 3 + 4     = seed.len() + 10
// 5: seed.len() + 1 + 2 + 3 + 4 + 5 = seed.len() + 15
// N: seed.len() + N * (N + 1) / 2
//
// total length > start + length
// seed.len() + N * (N + 1) / 2 > start + length
// N * (N + 1) / 2 > start + length - seed.len()
// N * (N + 1) > 2 * (start + length - seed.len())
// N^2 + N - 2 * (start + length - seed.len()) > 0
// quadratic formula:
// (-1 + sqrt(1 + 8 * (start + length - seed.len())) / 2

fn password_steps(seed_length: usize, required_length: usize) -> usize {
    if required_length <= seed_length {
        return 0
    }

    let steps = ((-1.0 + f32::sqrt(1.0 + 8.0 * (required_length - seed_length) as f32)) / 2.0).ceil() as usize;
    steps
}

fn password_length(seed_length: usize, num_steps: usize) -> usize {
    seed_length + num_steps * (num_steps + 1) / 2
}

fn allocate_password(seed: &str, capacity: usize) -> Vec<char> {
    let mut result = Vec::with_capacity(capacity);
    result.extend(seed.chars());
    result
}

#[derive(Debug, Error)]
enum ExtendPasswordError {
    #[error("Password '{password}' too short for step {step}")]
    PasswordTooShort { password: String, step: usize },
}

fn extend_password(password: &mut Vec<char>, step: usize) -> Result<(), ExtendPasswordError> {
    use ExtendPasswordError::*;

    if password.len() < 2 * step - 1 {
        Err(PasswordTooShort { password: password.iter().collect(), step })?;
    }

    for index in (step - 1 .. 2 * step - 1).rev() {
        password.push(password[index]);
    }

    Ok(())
}

fn find_password(seed: &str, start: usize, length: usize) -> String {
    let steps = password_steps(seed.len(), start + length);
    let capacity = password_length(seed.len(), steps);
    let mut password = allocate_password(seed, capacity);

    for step in 1..=steps {
        extend_password(&mut password, step).unwrap();
    }

    password[start - 1 .. start + length - 1].iter().collect()
}

fn get_password_character(index: usize, seed: &str) -> char {
    if index < seed.len() {
        seed.chars().nth(index).unwrap()
    } else {
        let step = password_steps(seed.len(), index + 1);
        let step_first_char = password_length(seed.len(), step) - step;
        let sub_index = index - step_first_char;
        let start_index = step - 1;
        let index = 2 * start_index - sub_index;
        get_password_character(index, seed)
    }
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    let instructions = input.parse::<Instructions>()?;
    // Ok(find_password(&instructions.seed, instructions.start, instructions.length))

    Ok((instructions.start .. instructions.start + instructions.length)
        .map(|index| get_password_character(index - 1, &instructions.seed))
        .collect())
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    let mut instructions = input.parse::<Instructions>()?;
    instructions.start += 100_000_000_000_000;

    Ok((instructions.start .. instructions.start + instructions.length)
        .map(|index| get_password_character(index - 1, &instructions.seed))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INSTRUCTIONS: &'static str = "\
        Seed: abcde\n\
        Password start: 60\n\
        Password length: 8\n\
    ";

    mod common {
        use super::*;

        #[test]
        fn can_make_password() -> anyhow::Result<()> {
            let seed = "abcde";
            let start = 60;
            let length = 8;

            let steps = password_steps(seed.len(), start + length);
            let capacity = password_length(seed.len(), steps);
            let password = allocate_password(seed, capacity);

            assert_eq!(password.iter().collect::<String>(), seed);
            assert_eq!(password.capacity(), capacity);
            Ok(())
        }

        #[test]
        fn can_extend_password() -> anyhow::Result<()> {
            let seed = "abcde";
            let start = 60;
            let length = 8;

            let steps = password_steps(seed.len(), start + length);
            let capacity = password_length(seed.len(), steps);
            let mut password = allocate_password(seed, capacity);

            extend_password(&mut password, 1)?;
            assert_eq!(password.iter().collect::<String>(), "abcdea");

            extend_password(&mut password, 2)?;
            assert_eq!(password.iter().collect::<String>(), "abcdeacb");

            extend_password(&mut password, 3)?;
            assert_eq!(password.iter().collect::<String>(), "abcdeacbedc");

            Ok(())
        }

        #[test]
        fn can_find_password() -> anyhow::Result<()> {
            let seed = "abcde";
            let start = 60;
            let length = 8;

            let password = find_password(seed, start, length);
            assert_eq!(password, "dceacbed");

            Ok(())
        }

        #[test]
        fn can_parse_instructions() -> anyhow::Result<()> {
            let instructions = EXAMPLE_INSTRUCTIONS.parse::<Instructions>()?;
            assert_eq!(instructions.seed, "abcde");
            assert_eq!(instructions.start, 60);
            assert_eq!(instructions.length, 8);
            Ok(())
        }

        #[test]
        fn can_get_password_characters_1() -> anyhow::Result<()> {
            assert_eq!(get_password_character(0, "abcde"), 'a');
            assert_eq!(get_password_character(1, "abcde"), 'b');
            assert_eq!(get_password_character(2, "abcde"), 'c');
            assert_eq!(get_password_character(3, "abcde"), 'd');
            assert_eq!(get_password_character(4, "abcde"), 'e');
            Ok(())
        }

        #[test]
        fn can_get_password_characters_2() -> anyhow::Result<()> {
            let seed = "abcde";
            let start = 6;
            let length = 5;
            let password = find_password(seed, start, length);

            for index in 0..length {
                assert_eq!(
                    get_password_character(start - 1 + index, seed),
                    password.chars().nth(index).unwrap()
                )
            }

            Ok(())
        }
    }

    mod part1 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            assert_eq!(part1(EXAMPLE_INSTRUCTIONS)?, "dceacbed");
            Ok(())
        }
    }

    mod part2 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            assert_eq!(part2(EXAMPLE_INSTRUCTIONS)?, "edebcaac");
            Ok(())
        }
    }
}
