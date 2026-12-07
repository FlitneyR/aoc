use tokio::task::JoinHandle;
use std::sync::Arc;
use crate::common::SolutionWrapper;
use crate::data_source::DataSource;

mod data_source;
mod common;

// todo!("import days here e.g. mod day1; mod day2; etc.")

struct SolutionResult {
    name: &'static str,
    duration: std::time::Duration,
    result: anyhow::Result<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let start = std::time::Instant::now();

    let data_source = Arc::new(DataSource::new(todo!("Put the current year here")));
    let mut handles = Vec::<JoinHandle<anyhow::Result<SolutionResult>>>::new();

    let solutions: &[SolutionWrapper] = &[
        todo!("Put solutions here, e.g. solution!(day1::part1)")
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
