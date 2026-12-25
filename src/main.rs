//! `compass-search`: a small parallel text search that respects `.gitignore`.

mod cli;
mod context;
mod file_search;
mod globs;
mod headings;
mod hyperlink;
mod json;
mod lines;
mod matches;
mod output;
mod pattern;
mod pattern_file;
mod render;
mod report;
mod search;
mod source;
mod stats;
mod stdin;
mod stream;
mod types;
mod units;
mod walk;

use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = cli::Args::from_command_line();
    let result = if args.type_list {
        types::print_list(&args.type_definitions, io::stdout()).map(|()| search::Outcome::Matched)
    } else {
        search::run(&args)
    };
    match result {
        Ok(outcome) => outcome.exit_code(),
        Err(error) => {
            report::error(&error);
            search::Outcome::Failed.exit_code()
        }
    }
}
