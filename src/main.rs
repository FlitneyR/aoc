use tokio::task::JoinHandle;
use std::sync::Arc;
use crate::data_source::DataSource;

mod data_source;
mod common;
mod day1;
mod day2;
mod day3;
mod day4;

macro_rules! run {
    ($data_source:ident, $day:ident, $part:ident) => { {
        let data_source = $data_source.clone();
        tokio::spawn(async move {
            let input = data_source.fetch_data($day::INDEX).await?;
            let start = std::time::Instant::now();
            let result = $day::$part(&input)?;
            let duration = start.elapsed();
            println!("{} {}: {} ({duration:?})", stringify!($day), stringify!($part), result);
            Ok::<(), anyhow::Error>(())
        })
    } };
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let start = std::time::Instant::now();

    let data_source = Arc::new(DataSource::new(2026));
    let mut handles = Vec::<JoinHandle<anyhow::Result<()>>>::new();

    handles.push(run!(data_source, day1, part1));
    handles.push(run!(data_source, day1, part2));
    handles.push(run!(data_source, day2, part1));
    handles.push(run!(data_source, day2, part2));
    handles.push(run!(data_source, day3, part1));
    handles.push(run!(data_source, day3, part2));
    handles.push(run!(data_source, day4, part1));
    handles.push(run!(data_source, day4, part2));

    for handle in handles {
        handle.await??;
    }

    let duration = start.elapsed();
    println!("Completed in {duration:?}");

    Ok(())
}
