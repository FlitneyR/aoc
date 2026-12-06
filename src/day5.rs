use std::collections::{HashSet, LinkedList};
use std::str::FromStr;
use anyhow::Context;
use thiserror::Error;
use crate::declare_day;
use std::rc::Rc;

declare_day!(5);

#[derive(Debug, Clone, PartialEq)]
struct Microwave {
    value: usize,
    instructions: Rc<[Instruction]>,
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Instruction {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octalise,
    Backspace,
}

#[derive(Debug, Error)]
enum InstructionParseError{
    #[error("Malformed instruction: {0}")]
    Malformed(String),
    #[error(transparent)]
    Unexpected(#[from] anyhow::Error),
}

impl Microwave {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Self { instructions: instructions.into(), value: 0 }
    }

    pub fn find_all_reachable_values_button_limit(&self, depth: usize) -> HashSet<usize> {
        let mut reachable_values = HashSet::new();
        reachable_values.insert(self.value);

        if depth == 0 { return reachable_values; }

        for instruction in self.instructions.iter() {
            if let Some(other) = self.enact(*instruction) {
                reachable_values.extend(other.find_all_reachable_values_button_limit(depth - 1))
            }
        }

        reachable_values
    }

    pub fn find_all_reachable_values_digit_limit(&self, digit_limit: usize) -> HashSet<usize> {
        let mut seen_states = HashSet::<usize>::new();
        let mut next_states = LinkedList::<usize>::new();

        next_states.push_back(self.value);

        while let Some(state) = next_states.pop_front() {
            for instruction in self.instructions.iter() {
                if let Some(other) = self.clone_with_value(state).enact(*instruction) {
                    if seen_states.contains(&other.value) {
                        continue;
                    }

                    if other.value >= 10usize.pow(digit_limit as u32) {
                        continue;
                    }

                    seen_states.insert(other.value);
                    next_states.push_back(other.value);
                }
            }
        }

        seen_states
    }

    pub fn enact_mut(&mut self, instruction: Instruction) {
        if let Some(new_self) = self.enact(instruction) {
            *self = new_self;
        }
    }

    // returns true if the instruction has any effect
    pub fn enact(&self, instruction: Instruction) -> Option<Self> {
        let result = match instruction {
            Instruction::Append(digit) => { self.append_digit(digit) }
            Instruction::Multiply(rhs) => { self.multiply(rhs) }
            Instruction::Divide(rhs) => { self.divide(rhs) }
            Instruction::Replace(from, to) => { self.replace(from, to) }
            Instruction::Octalise => { self.octalise() }
            Instruction::Backspace => { self.backspace() }
        };

        if result.value == self.value { None } else { Some(result) }
    }

    fn clone_with_value(&self, value: usize) -> Self {
        Self { instructions: self.instructions.clone(), value }
    }

    fn string_manip(&self, f: impl Fn(&str) -> String) -> Self {
        let string_rep = self.value.to_string();
        let new_string_rep = f(&string_rep);
        self.clone_with_value(new_string_rep.parse().expect(&format!("Invalid string: {new_string_rep}")))
    }

    pub fn append_digit(&self, digit: usize) -> Self {
        self.string_manip(|string| string.to_owned() + &digit.to_string())
    }

    pub fn multiply(&self, rhs: usize) -> Self {
        self.clone_with_value(self.value * rhs)
    }

    pub fn divide(&self, rhs: usize) -> Self {
        self.clone_with_value(self.value / rhs)
    }

    pub fn replace(&self, from: usize, to: usize) -> Self {
        self.string_manip(|string| string.replace(&from.to_string(), &to.to_string()))
    }

    pub fn octalise(&self) -> Self {
        self.clone_with_value(format!("{:o}", self.value).parse().expect("Invalid octal string"))
    }

    pub fn backspace(&self) -> Self {
        self.clone_with_value(self.value / 10)
    }
}

impl FromStr for Instruction {
    type Err = InstructionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[oct]" {
            return Ok(Instruction::Octalise);
        }

        if s == "[bksp]" {
            return Ok(Instruction::Backspace);
        }

        if let Some(captures) = regex::regex!(r"\[([0-9])\]").captures(s) {
            let num = captures
                .get(1)
                .ok_or(InstructionParseError::Malformed(s.to_string()))?
                .as_str()
                .parse::<usize>()
                .context(format!("Invalid number: {s}"))?;

            return Ok(Instruction::Append(num));
        }

        if let Some(captures) = regex::regex!(r"\[\*([0-9])\]").captures(s) {
            let num = captures
                .get(1)
                .ok_or(InstructionParseError::Malformed(s.to_string()))?
                .as_str()
                .parse::<usize>()
                .context(format!("Invalid number: {s}"))?;

            return Ok(Instruction::Multiply(num));
        }

        if let Some(captures) = regex::regex!(r"\[/([0-9])\]").captures(s) {
            let num = captures
                .get(1)
                .ok_or(InstructionParseError::Malformed(s.to_string()))?
                .as_str()
                .parse::<usize>()
                .context(format!("Invalid number: {s}"))?;

            return Ok(Instruction::Divide(num));
        }

        if let Some(captures) = regex::regex!(r"\[([0-9])->([0-9])\]").captures(s) {
            let from = captures
                .get(1)
                .ok_or(InstructionParseError::Malformed(s.to_string()))?
                .as_str()
                .parse::<usize>()
                .context(format!("Invalid number: {s}"))?;

            let to = captures
                .get(2)
                .ok_or(InstructionParseError::Malformed(s.to_string()))?
                .as_str()
                .parse::<usize>()
                .context(format!("Invalid number: {s}"))?;

            return Ok(Instruction::Replace(from, to));
        }

        Err(InstructionParseError::Malformed(s.to_string()))
    }
}

pub fn part1(input: &str) -> anyhow::Result<usize> {
    let buttons = input.split(' ')
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    let microwave = Microwave::new(buttons);

    let sum = microwave.find_all_reachable_values_button_limit(3)
        .iter()
        .sum();

    Ok(sum)
}

pub fn part2(input: &str) -> anyhow::Result<usize> {
    let buttons = input.split(' ')
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    let microwave = Microwave::new(buttons);

    let sum = microwave.find_all_reachable_values_digit_limit(4)
        .iter()
        .sum();

    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod instruction {
        use super::*;

        #[test]
        fn parse_append() -> anyhow::Result<()> {
            let instruction = "[3]".parse::<Instruction>()?;
            assert_eq!(instruction, Instruction::Append(3));
            Ok(())
        }

        #[test]
        fn parse_multiply() -> anyhow::Result<()> {
            let instruction = "[*2]".parse::<Instruction>()?;
            assert_eq!(instruction, Instruction::Multiply(2));
            Ok(())
        }

        #[test]
        fn parse_divide() -> anyhow::Result<()> {
            let instruction = "[/4]".parse::<Instruction>()?;
            assert_eq!(instruction, Instruction::Divide(4));
            Ok(())
        }

        #[test]
        fn parse_replace() -> anyhow::Result<()> {
            let instruction = "[3->5]".parse::<Instruction>()?;
            assert_eq!(instruction, Instruction::Replace(3, 5));
            Ok(())
        }

        #[test]
        fn parse_octalise() -> anyhow::Result<()> {
            let instruction = "[oct]".parse::<Instruction>()?;
            assert_eq!(instruction, Instruction::Octalise);
            Ok(())
        }

        #[test]
        fn parse_backspace() -> anyhow::Result<()> {
            let instruction = "[bksp]".parse::<Instruction>()?;
            assert_eq!(instruction, Instruction::Backspace);
            Ok(())
        }
    }

    mod part1 {
        use super::*;

        #[test]
        fn append() {
            let mut microwave = Microwave::new(vec![]);
            microwave.enact_mut(Instruction::Append(8));
            assert_eq!(microwave.value, 8);
            microwave.enact_mut(Instruction::Append(7));
            assert_eq!(microwave.value, 87);
            microwave.enact_mut(Instruction::Append(6));
            assert_eq!(microwave.value, 876);
        }

        #[test]
        fn multiply() {
            let mut microwave = Microwave::new(vec![]);
            microwave.enact_mut(Instruction::Append(8));
            microwave.enact_mut(Instruction::Multiply(2));
            assert_eq!(microwave.value, 16);
        }

        #[test]
        fn divide() {
            let mut microwave = Microwave::new(vec![]);
            microwave.enact_mut(Instruction::Append(8));
            microwave.enact_mut(Instruction::Divide(2));
            assert_eq!(microwave.value, 4);
        }

        #[test]
        fn replace() {
            let mut microwave = Microwave::new(vec![]);
            microwave.enact_mut(Instruction::Append(8));
            microwave.enact_mut(Instruction::Append(3));
            microwave.enact_mut(Instruction::Append(3));
            microwave.enact_mut(Instruction::Replace(3, 5));
            assert_eq!(microwave.value, 855);
        }

        #[test]
        fn octalise() {
            let mut microwave = Microwave::new(vec![]);
            microwave.enact_mut(Instruction::Append(8));
            microwave.enact_mut(Instruction::Append(3));
            microwave.enact_mut(Instruction::Append(3));
            microwave.enact_mut(Instruction::Octalise);
            assert_eq!(microwave.value, 1501);
        }

        #[test]
        fn backspace() {
            let mut microwave = Microwave::new(vec![]);
            microwave.enact_mut(Instruction::Append(8));
            microwave.enact_mut(Instruction::Append(3));
            microwave.enact_mut(Instruction::Append(3));
            microwave.enact_mut(Instruction::Backspace);
            assert_eq!(microwave.value, 83);
        }

        #[test]
        fn find_all_reachable1() {
            let microwave = Microwave::new(vec![
                Instruction::Append(1),
            ]);
            let all_values = microwave.find_all_reachable_values_button_limit(1);
            assert_eq!(all_values, HashSet::from_iter(vec![0, 1]));
        }

        #[test]
        fn find_all_reachable2() {
            let microwave = Microwave::new(vec![
                Instruction::Append(1),
            ]);
            let all_values = microwave.find_all_reachable_values_button_limit(2);
            assert_eq!(all_values, HashSet::from_iter(vec![
                // zero steps
                0,
                // one step
                1,
                // two steps
                11,
            ]));
        }

        #[test]
        fn find_all_reachable3() {
            let microwave = Microwave::new(vec![
                Instruction::Append(1),
                Instruction::Append(2),
                Instruction::Multiply(2),
            ]);
            let all_values = microwave.find_all_reachable_values_button_limit(2);
            assert_eq!(all_values, HashSet::from_iter(vec![
                // zero steps
                0,

                // one step
                1,
                2,

                // two steps
                11,
                21,
                12,
                22,
                4,
            ]));
        }

        #[test]
        fn test1() -> anyhow::Result<()> {
            let result = part1("[9] [*9] [/2] [1->9] [oct] [bksp]")?;
            assert_eq!(result, 4268);
            Ok(())
        }
    }

    mod part2 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            let result = part2("[9] [*9] [/2] [1->9] [oct] [bksp]")?;
            assert_eq!(result, 35332647);
            Ok(())
        }

        #[test]
        fn test2() -> anyhow::Result<()> {
            let result = part2("[1]")?;
            assert_eq!(result, 1 + 11 + 111 + 1111);
            Ok(())
        }
    }
}
