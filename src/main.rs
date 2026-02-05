use rust_log_analyzer::{cli, run};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let options = cli::parse_args()?;
    run(options)?;
    Ok(())
}
