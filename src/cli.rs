//! Command line arguments.

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use crate::pattern::{CaseMode, Syntax};
use crate::render::{Color, Context};
use crate::search::Mode;

#[cfg(test)]
mod tests;

const MAX_THREADS: i64 = 256;

/// Search files in parallel, respecting .gitignore.
///
/// Exit status is 0 when a line matched, 1 when none did and 2 when an error occurred.
#[derive(Debug, Parser)]
#[command(version)]
pub struct Args {
    /// Regular expression to look for (use `--` before a pattern that starts with a dash)
    ///
    /// Absent only with `--type-list`.
    #[arg(required_unless_present = "type_list")]
    pub pattern: Option<String>,

    /// Files or directories to search [default: current directory]
    pub paths: Vec<PathBuf>,

    /// Treat the pattern as literal text instead of a regular expression
    #[arg(short = 'F', long)]
    pub fixed_strings: bool,

    /// Match upper and lower case letters alike
    #[arg(short, long)]
    pub ignore_case: bool,

    /// Show N lines after each match
    #[arg(short = 'A', long, value_name = "N")]
    pub after_context: Option<usize>,

    /// Show N lines before each match
    #[arg(short = 'B', long, value_name = "N")]
    pub before_context: Option<usize>,

    /// Show N lines before and after each match
    #[arg(short = 'C', long, value_name = "N", default_value_t = 0)]
    pub context: usize,

    /// Search only files of this type, e.g. rust, py, js (repeatable)
    #[arg(short = 't', long = "type", value_name = "TYPE")]
    pub types: Vec<String>,

    /// List the types known to --type and exit
    #[arg(long, exclusive = true)]
    pub type_list: bool,

    /// Search only files matching this glob, or skip them with a leading `!` (repeatable)
    #[arg(short, long = "glob", value_name = "GLOB")]
    pub globs: Vec<String>,

    /// Print only the number of matching lines per file
    #[arg(short, long, conflicts_with = "files_with_matches")]
    pub count: bool,

    /// Print only the names of files that match
    #[arg(short = 'l', long)]
    pub files_with_matches: bool,

    /// Also search files that .gitignore and similar files exclude
    #[arg(long)]
    pub no_ignore: bool,

    /// Also search hidden files and directories
    #[arg(long)]
    pub hidden: bool,

    /// Shorten printed lines to about N bytes, 0 for never [default: 1000 on a terminal, otherwise 0]
    #[arg(long, value_name = "N")]
    pub max_columns: Option<usize>,

    /// Number of search threads [default: one per CPU]
    #[arg(short = 'j', long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..=MAX_THREADS))]
    pub threads: Option<u16>,

    /// When to colour the output
    #[arg(long, value_name = "WHEN", value_enum, default_value_t = ColorChoice::Auto)]
    pub color: ColorChoice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ColorChoice {
    /// Only when standard output is a terminal
    Auto,
    Always,
    Never,
}

/// What standard output is connected to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    ColorTerminal,
    PlainTerminal,
    PipeOrFile,
}

const TERMINAL_MAX_COLUMNS: usize = 1000;

impl Args {
    pub fn syntax(&self) -> Syntax {
        if self.fixed_strings { Syntax::Literal } else { Syntax::Regex }
    }

    pub fn case_mode(&self) -> CaseMode {
        if self.ignore_case { CaseMode::Insensitive } else { CaseMode::Sensitive }
    }

    pub fn mode(&self) -> Mode {
        if self.files_with_matches {
            Mode::FileNames
        } else if self.count {
            Mode::Count
        } else {
            Mode::Lines
        }
    }

    pub fn context(&self) -> Context {
        Context {
            before: self.before_context.unwrap_or(self.context),
            after: self.after_context.unwrap_or(self.context),
        }
    }

    pub fn color(&self, destination: Destination) -> Color {
        match (self.color, destination) {
            (ColorChoice::Always, _) | (ColorChoice::Auto, Destination::ColorTerminal) => Color::On,
            _ => Color::Off,
        }
    }

    /// The longest line to print in full, or `None` for no limit.
    pub fn line_limit(&self, destination: Destination) -> Option<usize> {
        match (self.max_columns, destination) {
            (Some(0), _) | (None, Destination::PipeOrFile) => None,
            (Some(limit), _) => Some(limit),
            (None, _) => Some(TERMINAL_MAX_COLUMNS),
        }
    }
}
