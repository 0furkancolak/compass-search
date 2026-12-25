//! Command line arguments.

use std::ffi::OsString;
use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, ValueEnum};

use crate::context::Context;
use crate::matches::Selection;
use crate::pattern::{Boundary, CaseMode, Options, Reach, Syntax};
use crate::render::{Color, Part};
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
    /// Regular expression to look for (use `--` or `-e` for one that starts with a dash)
    ///
    /// With `-e` or `-f`, there is no such argument and all arguments are paths.
    #[arg(value_name = "PATTERN", required_unless_present_any = ["type_list", "patterns", "pattern_files"])]
    first_argument: Option<OsString>,

    /// Files or directories to search, `-` for standard input
    /// [default: standard input if it is a pipe or a file, otherwise the current directory]
    pub paths: Vec<PathBuf>,

    /// Pattern to look for (repeatable, a line matches if any pattern does)
    #[arg(short = 'e', long = "regexp", value_name = "PATTERN", allow_hyphen_values = true)]
    pub patterns: Vec<String>,

    /// Read patterns from a file, one per line, `-` for standard input (repeatable)
    #[arg(short = 'f', long = "file", value_name = "FILE")]
    pub pattern_files: Vec<PathBuf>,

    /// Treat the pattern as literal text instead of a regular expression
    #[arg(short = 'F', long)]
    pub fixed_strings: bool,

    /// Match upper and lower case letters alike
    #[arg(short, long, overrides_with_all = ["smart_case", "case_sensitive"])]
    pub ignore_case: bool,

    /// Like --ignore-case, unless a pattern contains a capital letter
    #[arg(short = 'S', long, overrides_with_all = ["ignore_case", "case_sensitive"])]
    pub smart_case: bool,

    /// Tell upper and lower case letters apart (the default)
    #[arg(short = 's', long, overrides_with_all = ["ignore_case", "smart_case"])]
    pub case_sensitive: bool,

    /// Match whole words only
    #[arg(short, long)]
    pub word_regexp: bool,

    /// Select the lines that do not match
    #[arg(short = 'v', long)]
    pub invert_match: bool,

    /// Let matches span lines
    #[arg(short = 'U', long, conflicts_with_all = ["invert_match", "only_matching", "max_count", "count", "json"])]
    pub multiline: bool,

    /// Select at most N lines per file
    #[arg(short, long, value_name = "N")]
    pub max_count: Option<usize>,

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

    /// Print only the matching parts, each on its own line
    #[arg(short, long)]
    pub only_matching: bool,

    /// Print only the number of matching lines per file
    #[arg(short, long, conflicts_with = "files_with_matches")]
    pub count: bool,

    /// Print only the names of files that match
    #[arg(short = 'l', long)]
    pub files_with_matches: bool,

    /// Print one JSON message per line, in the format of `rg --json`
    #[arg(long, conflicts_with_all = ["only_matching", "count", "files_with_matches"])]
    pub json: bool,

    /// Order of the files in the output (`path` searches on a single thread)
    #[arg(long, value_name = "ORDER", value_enum, default_value_t = SortOrder::None)]
    pub sort: SortOrder,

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum SortOrder {
    /// Whichever file is done first
    None,
    Path,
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
    /// Reads the command line. Exits with a message if it is wrong.
    pub fn from_command_line() -> Self {
        Self::parse().with_pattern().unwrap_or_else(|error| error.exit())
    }

    /// Decides whether the first argument is a pattern or a path.
    fn with_pattern(mut self) -> Result<Self, clap::Error> {
        let Some(argument) = self.first_argument.take() else {
            return Ok(self);
        };
        if self.patterns.is_empty() && self.pattern_files.is_empty() {
            let pattern = argument.into_string().map_err(|_| {
                Self::command().error(ErrorKind::InvalidUtf8, "the pattern is not valid UTF-8")
            })?;
            self.patterns.push(pattern);
        } else {
            self.paths.insert(0, argument.into());
        }
        Ok(self)
    }

    pub fn pattern_options(&self) -> Options {
        Options {
            syntax: if self.fixed_strings { Syntax::Literal } else { Syntax::Regex },
            case_mode: self.case_mode(),
            boundary: if self.word_regexp { Boundary::WholeWord } else { Boundary::Anywhere },
            reach: if self.multiline { Reach::MultiLine } else { Reach::SingleLine },
        }
    }

    fn case_mode(&self) -> CaseMode {
        if self.ignore_case {
            CaseMode::Insensitive
        } else if self.smart_case {
            CaseMode::Smart
        } else {
            CaseMode::Sensitive
        }
    }

    pub fn selection(&self) -> Selection {
        if self.invert_match { Selection::NotMatching } else { Selection::Matching }
    }

    /// Lines selected by `-v` have no matching parts, so they are printed whole.
    pub fn part(&self) -> Part {
        if self.only_matching && !self.invert_match { Part::MatchesOnly } else { Part::WholeLine }
    }

    pub fn mode(&self) -> Mode {
        if self.files_with_matches {
            Mode::FileNames
        } else if self.count {
            Mode::Count
        } else if self.json {
            Mode::Json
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
