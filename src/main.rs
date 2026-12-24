//! `compass-search`: a small parallel text search that respects `.gitignore`.

mod cli;
mod globs;
mod lines;
mod output;
mod pattern;
mod render;
mod report;
mod search;
mod source;
mod stdin;
mod types;
mod walk;

use std::io;
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let args = cli::Args::parse();
    let result = match &args.pattern {
        Some(pattern) => search::run(&args, pattern),
        None => types::print_list(io::stdout()).map(|()| search::Outcome::Matched).map_err(Into::into),
    };
    match result {
        Ok(outcome) => outcome.exit_code(),
        Err(error) => {
            report::error(&error);
            search::Outcome::Failed.exit_code()
        }
    }
}
