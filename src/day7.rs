use anyhow::anyhow;
use crate::declare_day;

declare_day!(7);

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

    mod part1 {
        use super::*;

        #[test]
        fn test1() -> anyhow::Result<()> {
            let result = part1(TEST_INPUT)?;
            assert_eq!(result, "10185,13797");
            Ok(())
        }
    }
}
