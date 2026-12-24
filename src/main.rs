//! `compass-search`: a small parallel text search that respects `.gitignore`.

mod cli;
mod lines;
mod output;
mod pattern;
mod render;
mod report;
mod search;
mod source;
mod walk;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let args = cli::Args::parse();
    match search::run(&args) {
        Ok(outcome) => outcome.exit_code(),
        Err(error) => {
            report::error(&error);
            search::Outcome::Failed.exit_code()
        }
    }
}
