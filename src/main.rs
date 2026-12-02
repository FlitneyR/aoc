use crate::data_source::DataSource;

mod data_source;
mod day1;
mod day2;

macro_rules! run {
    ($data_source:ident, $day:ident, $part:ident) => { {
        let start = std::time::Instant::now();
        let result = $day::$part(&$data_source.fetch_data($day::INDEX).await?)?;
        let duration = start.elapsed();
        println!("{} {}: {} ({duration:?})", stringify!($day), stringify!($part), result);
    } };
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut data_source = DataSource::new();

    run!(data_source, day1, part1);
    run!(data_source, day1, part2);
    run!(data_source, day2, part1);
    run!(data_source, day2, part2);

    Ok(())
}
