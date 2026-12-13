//! powerdocu-rs: generate Markdown documentation for a Power Platform
//! solution. A Rust port of the solution part of PowerDocu
//! (https://github.com/modery/PowerDocu, MIT license, by Rene Modery).

mod markdown;
mod model;
mod parse;
mod source;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use std::time::Instant;

/// Generate documentation for a Power Platform solution (.zip or unpacked folder).
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Solution .zip file(s) or unpacked solution folder(s)
    #[arg(required = true)]
    input: Vec<PathBuf>,

    /// Output folder. Each solution gets a sub-folder.
    #[arg(short, long, default_value = "docs")]
    out: PathBuf,

    /// Also list the standard system columns (createdon, ownerid, ...)
    #[arg(long)]
    all_columns: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let opts = markdown::Options {
        include_default_columns: cli.all_columns,
    };
    for input in &cli.input {
        let start = Instant::now();
        let files = source::SolutionFiles::open(input)?;
        let solution = parse::parse_solution(&files)?;
        let dir = cli.out.join(&solution.unique_name);
        let written = markdown::write_all(&solution, &dir, &opts)?;
        println!(
            "{} {} -> {} ({} files, {} tables, {} flows) in {:.1?}",
            solution.display_name,
            solution.version,
            dir.display(),
            written.len(),
            solution.tables.len(),
            solution.flows.len(),
            start.elapsed()
        );
    }
    Ok(())
}
