use std::cell::RefCell;
use crate::data_source::DataSource;

mod day1;
mod data_source;

const DATA_SOURCE: RefCell<DataSource> = RefCell::new(DataSource::new());

macro_rules! run {
    ($day:ident, $part:ident) => { {
        let start = std::time::Instant::now();
        let result = $day::$part(&DATA_SOURCE.get_mut().fetch_data($day::INDEX).await?).await?;
        let duration = start.elapsed();
        println!("{} {}: {} ({duration:?})", stringify!($day), stringify!($part), result);
    } };
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    run!(day1, part1);
    run!(day1, part2);

    Ok(())
}
