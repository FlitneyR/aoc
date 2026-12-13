use tokio::task::JoinHandle;
use std::sync::Arc;
use crate::common::SolutionWrapper;
use crate::data_source::DataSource;

mod data_source;
mod common;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day10;
mod day11;
mod day12;

struct SolutionResult {
    name: &'static str,
    duration: std::time::Duration,
    result: anyhow::Result<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let start = std::time::Instant::now();

    let data_source = Arc::new(DataSource::new(2026));
    let mut handles = Vec::<JoinHandle<anyhow::Result<SolutionResult>>>::new();

    let solutions: &[SolutionWrapper] = &[
        solution!(day1 ::part1),
        solution!(day1 ::part2),
        solution!(day2 ::part1),
        solution!(day2 ::part2),
        solution!(day3 ::part1),
        solution!(day3 ::part2),
        solution!(day4 ::part1),
        solution!(day4 ::part2),
        solution!(day5 ::part1),
        solution!(day5 ::part2),
        solution!(day6 ::part1),
        solution!(day6 ::part2),
        solution!(day7 ::part1),
        solution!(day7 ::part2),
        solution!(day8 ::part1),
        solution!(day8 ::part2),
        solution!(day9 ::part1),
        solution!(day9 ::part2),
        solution!(day10::part1),
        solution!(day10::part2),
        solution!(day11::part1),
        solution!(day11::part2),
        solution!(day12::part1),
        solution!(day12::part2),
    ];

    for solution in solutions.into_iter() {
        let data_source = data_source.clone();
        handles.push(tokio::spawn(async move {
            let input = data_source.fetch_data(solution.day_index).await?;
            let start = std::time::Instant::now();
            let result = (solution.solution)(&input);
            let duration = start.elapsed();

            Ok(SolutionResult {
                name: solution.name,
                result,
                duration
            })
        }))
    }

    for handle in handles {
        let result = handle.await??;
        println!(
            "{}: {} ({:?})",
            result.name,
            match result.result { Ok(result) => result.to_string(), Err(e) => e.to_string() },
            result.duration
        );
    }

    let duration = start.elapsed();
    println!("Completed in {duration:?}");

    Ok(())
}
