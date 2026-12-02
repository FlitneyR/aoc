pub const INDEX: usize = 1;

async fn get_counts(data: &String) -> anyhow::Result<Vec<(usize, usize)>> {
    let mut counts = std::collections::HashMap::<usize, usize>::new();

    for line in data.lines() {
        let num = line.parse::<usize>()?;
        *counts.entry(num).or_insert(0) += 1;
    }

    Ok(counts
        .into_iter()
        .collect())
}

pub async fn part1(data: &String) -> anyhow::Result<usize> {
    let mut counts = get_counts(data).await?;

    counts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    Ok(counts
        .iter()
        .take(3)
        .map(|(a, _)| a)
        .product())
}

pub async fn part2(data: &String) -> anyhow::Result<usize> {
    let mut counts = get_counts(data).await?;

    counts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().reverse());

    Ok(counts
        .iter()
        .take(3)
        .map(|(a, _)| a)
        .product())
}
