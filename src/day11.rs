use std::fmt::{Display, Formatter};
use std::range::RangeInclusive;
use std::str::FromStr;
use anyhow::{anyhow, Context};
use crate::declare_day;

declare_day!(11);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    Add(isize),
    Sub(isize),
}

impl Action {
    pub fn enact(&self, acc: isize) -> isize {
        match self {
            Action::Add(n) => acc + n,
            Action::Sub(n) => n - acc,
        }
    }

    pub fn enact_inverse(&self, result: isize) -> isize {
        match self {
            Action::Add(n) => result - n,
            Action::Sub(n) => n - result,
        }
    }

    pub fn enact_inverse_range(&self, range: RangeInclusive<isize>) -> RangeInclusive<isize> {
        let result = match self {
            Action::Add(n) => RangeInclusive::from(range.start + n ..= range.last + n),
            Action::Sub(n) => RangeInclusive::from(n - range.last ..= n - range.start),
        };

        assert!(result.start <= result.last);

        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Condition {
    GT(isize),
    LT(isize),
}

impl Condition {
    pub fn is_met(&self, acc: isize) -> bool {
        match self {
            Condition::GT(value) => acc > *value,
            Condition::LT(value) => acc < *value,
        }
    }

    // returns first the part of the range (if any) that meets the condition
    // then the part of the range (if any) that doesn't
    pub fn split(&self, range: RangeInclusive<isize>) -> (Option<RangeInclusive<isize>>, Option<RangeInclusive<isize>>) {
        match *self {
            Condition::GT(value) => {
                if range.start > value {
                    (Some(range), None)
                } else if range.last <= value {
                    (None, Some(range))
                } else {
                    (
                        Some(RangeInclusive::from(value + 1 ..= range.last)),
                        Some(RangeInclusive::from(range.start ..= value))
                    )
                }
            },
            Condition::LT(value) => {
                if range.last < value {
                    (Some(range), None)
                } else if range.start >= value {
                    (None, Some(range))
                } else {
                    (
                        Some(RangeInclusive::from(range.start ..= value - 1)),
                        Some(RangeInclusive::from(value ..= range.last))
                    )
                }
            },
        }
    }

    pub fn get_value(&self) -> isize {
        match self {
            Condition::GT(value) => *value,
            Condition::LT(value) => *value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Instruction {
    action: Action,
    condition: Option<Condition>,
}

impl Instruction {
    pub fn enact(&self, acc: isize) -> isize {
        if let Some(condition) = self.condition {
            if !condition.is_met(acc) {
                return acc;
            }
        }

        self.action.enact(acc)
    }

    // Every instruction has at most two ways of leading to a certain outcome
    // If there is no condition, this is trivial, we just invert the action.
    // If there is a condition, we might be able to reach the target by meeting the condition
    // and executing the action, or by not meeting the condition, and skipping the action
    pub fn reverse(&self, target: isize) -> [Option<isize>; 2] {
        match self.condition {
            None => {
                [Some(self.action.enact_inverse(target)), None]
            },
            Some(condition) => {
                let trivial = if !condition.is_met(target) {
                    // we can reach the target by doing nothing
                    Some(target)
                } else { None };

                let reverse = self.action.enact_inverse(target);
                let reverse = if condition.is_met(reverse) {
                    // we can reach the target by enacting the action
                    Some(reverse)
                } else { None };

                [trivial, reverse]
            }
        }
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let captures = regex::regex!(r"acc = (acc \+ (-?[0-9]+)|(-?[0-9]+) - acc)( if acc ([<>]) (-?[0-9]+))?")
            .captures(s)
            .context(format!("Unable to parse instruction: {s}"))?;

        let action = if let Some(value) = captures.get(2) {
            Action::Add(value.as_str().parse()?)
        } else if let Some(value) = captures.get(3) {
            Action::Sub(value.as_str().parse()?)
        } else {
            Err(anyhow!("Unable to parse instruction: {s}"))?
        };

        let condition = match captures.get(4) {
            Some(_) => {
                let value = captures
                    .get(6)
                    .context(format!("Unable to parse instruction: {s}"))?
                    .as_str()
                    .parse()?;

                Some(match captures.get(5).map(|m| m.as_str()) {
                    Some("<") => Condition::LT(value),
                    Some(">") => Condition::GT(value),
                    _ => Err(anyhow!("Unable to parse condition: {s}"))?,
                })
            },
            None => None
        };

        Ok(Self { action, condition })
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "acc = ")?;

        match self.action {
            Action::Add(value) => { write!(f, "acc + {value}")?; },
            Action::Sub(value) => { write!(f, "{value} - acc")?; },
        }

        match self.condition {
            None => {},
            Some(Condition::LT(value)) => { write!(f, " if acc < {value}")?; },
            Some(Condition::GT(value)) => { write!(f, " if acc > {value}")?; },
        }

        Ok(())
    }
}

#[derive(Debug)]
struct State {
    acc: isize,
}

impl State {
    pub fn new(value: isize) -> Self { Self { acc: value } }

    pub fn get_acc(&self) -> isize { self.acc }

    pub fn process(&mut self, program: &[Instruction]) {
        for instruction in program {
            self.acc = instruction.enact(self.acc);
        }
    }

    pub fn is_met(&self, condition: Condition) -> bool {
        condition.is_met(self.acc)
    }

    pub fn enact(&mut self, action: Action) {
        self.acc = action.enact(self.acc);
    }
}

#[derive(Debug)]
struct ReverseState {
    acc: Vec<RangeInclusive<isize>>,
}

impl ReverseState {
    pub fn new(value: isize) -> Self {
        let mut acc = Vec::new();
        acc.push((value ..= value).into());
        Self { acc }
    }

    pub fn merge_ranges(&mut self) {
        self.acc.sort_by_key(|range| range.start);

        for idx in (1..self.acc.len()).rev() {
            let lhs = self.acc[idx - 1];
            let rhs = self.acc[idx];

            if lhs.last + 1 >= rhs.start {
                self.acc.remove(idx);
                self.acc[idx - 1] = RangeInclusive::from(lhs.start ..= rhs.last);
            }
        }
    }

    pub fn get_acc_count(&mut self) -> usize {
        self.acc
            .iter()
            .map(|range| (range.last - range.start + 1) as usize)
            .sum()
    }

    pub fn process(&mut self, program: &[Instruction]) {
        let mut idx = 0;
        for instruction in program.iter().rev() {
            let max_range_length = self.acc.iter()
                .map(|range| range.iter().count())
                .max()
                .unwrap();

            idx += 1;
            println!("loops: {idx}");
            println!("instruction: {instruction}");
            println!("num ranges: {}", self.acc.len());
            println!("max range length: {max_range_length}");

            if instruction.condition.is_none() {
                for acc in &mut self.acc {
                    *acc = instruction.action.enact_inverse_range(*acc);
                }
            } else {
                let condition = instruction.condition.unwrap();
                let mut accumulator = Vec::with_capacity(self.acc.len() * 2);
                for &acc in &self.acc {
                    // the trivial case
                    // the condition is not met, and no action is taken
                    if let (_, Some(failed_condition)) = condition.split(acc) {
                        accumulator.push(failed_condition);
                    }

                    let before_action = instruction.action.enact_inverse_range(acc);
                    if let (Some(passed_condition), _) = condition.split(before_action) {
                        accumulator.push(passed_condition);
                    }
                }

                self.acc = accumulator;

                if self.acc.is_empty() { return }

                self.merge_ranges();
            }
        }
    }
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    let instructions = input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    let mut state = State::new(2026);
    state.process(&instructions);
    Ok(state.get_acc().to_string())
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    let instructions = input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    let mut state = ReverseState::new(2026);
    state.process(&instructions);
    Ok(state.get_acc_count().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = "\
    acc = acc + 48 if acc < 460\n\
    acc = 1538 - acc\n\
    acc = 2109 - acc if acc > 1055\n\
    acc = acc + 513\n\
    acc = acc + -8 if acc > 1554\n\
    acc = 3937 - acc\n\
    acc = 4773 - acc if acc > 2385\n\
    acc = acc + 1 if acc > 2380\n\
    acc = 4765 - acc if acc < 2382\n\
    acc = acc + -1 if acc < 2384\n\
    acc = 4769 - acc if acc < 2385\n\
    acc = acc + -359\n\
    ";

    mod common {
        use super::*;

        #[test]
        fn can_check_conditions() {
            let state = State::new(4);
            assert!(state.is_met(Condition::GT(2)));

            let state = State::new(16);
            assert!(state.is_met(Condition::LT(20)));

            let state = State::new(10);
            assert!(!state.is_met(Condition::LT(2)));
        }

        #[test]
        fn can_enact_actions() {
            let mut state = State::new(4);

            state.enact(Action::Add(1));
            assert_eq!(state.get_acc(), 5);

            state.enact(Action::Sub(18));
            assert_eq!(state.get_acc(), 13);
        }

        #[test]
        fn can_process_program_1() {
            let mut state = State::new(4);

            let instructions = [
                Instruction { action: Action::Add(1), condition: None },
                Instruction { action: Action::Sub(7), condition: None },
                Instruction { action: Action::Add(1), condition: None },
                Instruction { action: Action::Sub(7), condition: None },
            ];

            state.process(&instructions);
            assert_eq!(state.get_acc(), 4);
        }

        #[test]
        fn can_process_program_2() {
            let mut state = State::new(12);

            let instructions = [
                Instruction { action: Action::Add(-1), condition: None },
                Instruction { action: Action::Sub(10), condition: Some(Condition::LT(10)) },
                Instruction { action: Action::Add(-1), condition: None },
                Instruction { action: Action::Sub(10), condition: Some(Condition::LT(10)) },
                Instruction { action: Action::Add(-1), condition: None },
                Instruction { action: Action::Sub(10), condition: Some(Condition::LT(10)) },
                Instruction { action: Action::Add(-1), condition: None },
                Instruction { action: Action::Sub(10), condition: Some(Condition::LT(10)) },
            ];

            state.process(&instructions);
            assert_eq!(state.get_acc(), 10);
        }

        #[test]
        fn can_parse_instructions() {
            let instructions = EXAMPLE_INPUT
                .lines()
                .map(Instruction::from_str)
                .collect::<anyhow::Result<Vec<_>>>()
                .unwrap();

            use Action::*;
            use Condition::*;
            let expected = [
                Instruction { action: Add(48), condition: Some(LT(460)) },
                Instruction { action: Sub(1538), condition: None },
                Instruction { action: Sub(2109), condition: Some(GT(1055)) },
                Instruction { action: Add(513), condition: None },
                Instruction { action: Add(-8), condition: Some(GT(1554)) },
                Instruction { action: Sub(3937), condition: None },
                Instruction { action: Sub(4773), condition: Some(GT(2385)) },
                Instruction { action: Add(1), condition: Some(GT(2380)) },
                Instruction { action: Sub(4765), condition: Some(LT(2382)) },
                Instruction { action: Add(-1), condition: Some(LT(2384)) },
                Instruction { action: Sub(4769), condition: Some(LT(2385)) },
                Instruction { action: Add(-359), condition: None },
            ];

            assert_eq!(&instructions, &expected);
        }

        #[test]
        fn can_invert_instructions() {
            let instructions = EXAMPLE_INPUT
                .lines()
                .map(Instruction::from_str)
                .collect::<anyhow::Result<Vec<_>>>()
                .unwrap();

            let mut state = ReverseState::new(2026);
            state.process(&instructions);

            assert_eq!(
                state.get_acc_count(),
                [
                    412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447,
                    448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477,
                    478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507
                ].len()
            );
        }

        #[test]
        fn can_split_range() {
            let range = RangeInclusive::from(3 ..= 10);
            let (passed, failed) = Condition::GT(20).split(range);
            assert_eq!(passed, None);
            assert_eq!(failed, Some(RangeInclusive::from(3 ..= 10)));

            let (passed, failed) = Condition::LT(20).split(range);
            assert_eq!(passed, Some(RangeInclusive::from(3 ..= 10)));
            assert_eq!(failed, None);

            let (passed, failed) = Condition::GT(5).split(range);
            assert_eq!(passed, Some(RangeInclusive::from(6 ..= 10)));
            assert_eq!(failed, Some(RangeInclusive::from(3 ..= 5)));

            let (passed, failed) = Condition::LT(5).split(range);
            assert_eq!(passed, Some(RangeInclusive::from(3 ..= 4)));
            assert_eq!(failed, Some(RangeInclusive::from(5 ..= 10)));
        }
    }

    mod part1 {
        use super::*;

        #[test]
        fn test1() {
            assert_eq!(part1(EXAMPLE_INPUT).unwrap(), "3545");
        }
    }

    mod part2 {
        use super::*;

        #[test]
        fn test2() {
            assert_eq!(part2(EXAMPLE_INPUT).unwrap(), "40");
        }
    }
}
