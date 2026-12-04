use tokio::task::JoinHandle;
use std::sync::Arc;
use crate::common::SolutionWrapper;
use crate::data_source::DataSource;

mod data_source;
mod common;

// todo!("import days here e.g. mod day1; mod day2; etc.")

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let start = std::time::Instant::now();

    let data_source = Arc::new(DataSource::new(todo!("Put the current year here")));
    let mut handles = Vec::<JoinHandle<anyhow::Result<()>>>::new();

    let solutions: &[SolutionWrapper] = &[
        todo!("Put solutions here, e.g. solution!(day1::part1)")
    ];

    for solution in solutions.into_iter() {
        let data_source = data_source.clone();
        handles.push(tokio::spawn(async move {
            let input = data_source.fetch_data(solution.day_index).await?;
            let start = std::time::Instant::now();
            let result = (solution.solution)(&input)?;
            let duration = start.elapsed();

            println!("{}: {} ({:?})", solution.name, result, duration);

            Ok(())
        }))
    }

    for handle in handles {
        handle.await??;
    }

    let duration = start.elapsed();
    println!("Completed in {duration:?}");

    Ok(())
}
