use crate::declare_day;

declare_day!(1);

fn get_counts(input: &str) -> anyhow::Result<Vec<(usize, usize)>> {
    let mut counts = std::collections::HashMap::<usize, usize>::new();

    for line in input.lines() {
        let num = line.parse::<usize>()?;
        *counts.entry(num).or_insert(0) += 1;
    }

    Ok(counts
        .into_iter()
        .collect())
}

pub fn part1(input: &str) -> anyhow::Result<String> {
    let mut counts = get_counts(input)?;

    counts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    Ok(counts
        .iter()
        .take(3)
        .map(|(a, _)| a)
        .product::<usize>()
        .to_string())
}

pub fn part2(input: &str) -> anyhow::Result<String> {
    let mut counts = get_counts(input)?;

    counts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().reverse());

    Ok(counts
        .iter()
        .take(3)
        .map(|(a, _)| a)
        .product::<usize>()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    mod part1 {
        use super::*;
        #[test]
        fn test1() -> anyhow::Result<()> {
            assert_eq!(part1("\
                57\n\
                57\n\
                55\n\
                57\n\
                76\n\
                78\n\
                57\n\
                45\n\
                43\n\
                78\n\
                43\n\
                76\n\
                43\n\
                78\n\
                57\n\
                45\n\
                57\n\
                76\n\
                43\n\
                43\n\
                76\n\
            ")?, "186276");

            Ok(())
        }
    }

    mod part2 {
        use super::*;
        #[test]
        fn test1() -> anyhow::Result<()> {
            assert_eq!(part2("\
                57\n\
                57\n\
                55\n\
                57\n\
                76\n\
                78\n\
                57\n\
                45\n\
                43\n\
                78\n\
                43\n\
                76\n\
                43\n\
                78\n\
                57\n\
                45\n\
                57\n\
                76\n\
                43\n\
                43\n\
                76\n\
            ")?, "193050");
            Ok(())
        }
    }
}
