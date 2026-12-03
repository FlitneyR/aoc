pub const INDEX: usize = 1;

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

pub fn part1(input: &str) -> anyhow::Result<usize> {
    let mut counts = get_counts(input)?;

    counts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    Ok(counts
        .iter()
        .take(3)
        .map(|(a, _)| a)
        .product())
}

pub fn part2(input: &str) -> anyhow::Result<usize> {
    let mut counts = get_counts(input)?;

    counts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().reverse());

    Ok(counts
        .iter()
        .take(3)
        .map(|(a, _)| a)
        .product())
}
