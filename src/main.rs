//! `compass-search`: a small parallel text search that respects `.gitignore`.

mod cli;
mod completions;
mod config;
mod context;
mod file_search;
mod globs;
mod headings;
mod hyperlink;
mod interactive;
mod json;
mod lines;
mod matches;
mod output;
mod pattern;
mod pattern_file;
mod render;
mod report;
mod search;
mod small_file;
mod source;
mod stats;
mod stdin;
mod stream;
mod types;
mod units;
mod walk;

use std::error::Error;
use std::io;
use std::process::ExitCode;

use cli::Args;
use search::Outcome;

fn main() -> ExitCode {
    run()
        .unwrap_or_else(|error| {
            report::error(&error);
            Outcome::Failed
        })
        .exit_code()
}

fn run() -> Result<Outcome, Box<dyn Error>> {
    let args = Args::from_command_line()?;
    if let Some(shell) = args.completions {
        completions::print(shell).map(|()| Outcome::Matched)
    } else if args.interactive {
        interactive::run(&args).map(|()| Outcome::Matched)
    } else if args.type_list {
        types::print_list(&args.type_definitions, io::stdout()).map(|()| Outcome::Matched)
    } else {
        search::run(&args)
    }
}
