//! Command line arguments.

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, ValueEnum};
use clap_complete::Shell;

use crate::config::{self, Config};
use crate::context::{Context, HeadingContext};
use crate::file_search::Mode;
use crate::matches::Selection;
use crate::pattern::{Boundary, CaseMode, Options, Reach, Syntax};
use crate::render::{Color, Column, LineNumbers, Part};
use crate::source::Compressed;
use crate::units;

#[cfg(test)]
mod tests;

const MAX_THREADS: i64 = 256;

/// Search files in parallel, respecting .gitignore.
///
/// Exit status is 0 when a line matched, 1 when none did and 2 when an error occurred.
#[derive(Debug, Parser)]
#[command(version, args_override_self = true)]
pub struct Args {
    /// Regular expression to look for (use `--` or `-e` for one that starts with a dash)
    ///
    /// With `-e`, `-f` or `--files`, there is no such argument and all arguments are paths.
    #[arg(value_name = "PATTERN", required_unless_present_any = ["type_list", "completions", "interactive", "files", "patterns", "pattern_files"])]
    first_argument: Option<OsString>,

    /// Files or directories to search, `-` for standard input
    /// [default: standard input if it is a pipe or a file, otherwise the current directory]
    pub paths: Vec<PathBuf>,

    /// Open a screen that searches while you type and shows the file around each match.
    /// The pattern is optional then, and Enter opens the line in $VISUAL or $EDITOR
    #[arg(long, conflicts_with_all = ["output", "patterns", "pattern_files", "multiline", "only_matching", "replacement", "stats"])]
    pub interactive: bool,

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
    #[arg(short = 'U', long, conflicts_with_all = ["invert_match", "only_matching", "max_count", "count", "json", "vimgrep", "replacement", "stats"])]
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

    /// Also show the lines that contain the match according to the indentation, such as the start
    /// of its function
    #[arg(long, conflicts_with = "json")]
    pub heading_context: bool,

    /// Search only files of this type, e.g. rust, py, js (repeatable)
    #[arg(short = 't', long = "type", value_name = "TYPE")]
    pub types: Vec<String>,

    /// Skip files of this type (repeatable)
    #[arg(short = 'T', long = "type-not", value_name = "TYPE")]
    pub excluded_types: Vec<String>,

    /// Define a type or extend an existing one, e.g. 'web:*.{html,css}' (repeatable)
    #[arg(long = "type-add", value_name = "NAME:GLOB")]
    pub type_definitions: Vec<String>,

    /// List the types known to --type and exit
    #[arg(long, conflicts_with = "first_argument")]
    pub type_list: bool,

    /// Print a completion script for this shell and exit
    #[arg(long, value_name = "SHELL", conflicts_with = "first_argument")]
    pub completions: Option<Shell>,

    /// Ignore the file with the options for every search
    #[arg(long)]
    no_config: bool,

    /// Search only files matching this glob, or skip them with a leading `!` (repeatable)
    #[arg(short, long = "glob", value_name = "GLOB")]
    pub globs: Vec<String>,

    /// Descend at most N directories deep
    #[arg(long, value_name = "N")]
    pub max_depth: Option<usize>,

    /// Skip files larger than this, e.g. 500K or 10M
    #[arg(long, value_name = "SIZE", value_parser = units::parse_size)]
    pub max_filesize: Option<u64>,

    /// Search only files changed within this time, e.g. 30m, 2h, 3d or 1w
    #[arg(long, value_name = "TIME", value_parser = units::parse_duration)]
    pub changed_within: Option<Duration>,

    /// Search only files not changed within this time
    #[arg(long, value_name = "TIME", value_parser = units::parse_duration)]
    pub changed_before: Option<Duration>,

    /// Print only the matching parts, each on its own line
    #[arg(short, long)]
    pub only_matching: bool,

    /// Print line numbers (the default)
    #[arg(short = 'n', long, overrides_with = "no_line_number")]
    pub line_number: bool,

    /// Leave out line numbers. --json always has them
    #[arg(short = 'N', long, overrides_with = "line_number")]
    pub no_line_number: bool,

    /// Print the column of the first match, counted in bytes from 1
    #[arg(long)]
    pub column: bool,

    /// Print a line with path, line number and column for each match, as editors expect it
    #[arg(long, group = "output", conflicts_with = "only_matching")]
    pub vimgrep: bool,

    /// Show this text in place of each match, with $1 or ${name} for capture groups.
    /// Files are never changed
    #[arg(
        short = 'r',
        long = "replace",
        value_name = "TEXT",
        conflicts_with = "json",
        allow_hyphen_values = true
    )]
    pub replacement: Option<String>,

    /// Print totals after the output
    #[arg(long, conflicts_with_all = ["files", "json"])]
    pub stats: bool,

    /// Make paths clickable in terminals that support it, when colour is on
    #[arg(long)]
    pub hyperlink: bool,

    /// Print only the number of matching lines per file
    #[arg(short, long, group = "output")]
    pub count: bool,

    /// Print only the names of files that match
    #[arg(short = 'l', long, group = "output")]
    pub files_with_matches: bool,

    /// Print only the names of files without a match
    #[arg(long, group = "output")]
    pub files_without_match: bool,

    /// Print the names of the files that would be searched
    #[arg(long, group = "output")]
    pub files: bool,

    /// Print one JSON message per line, in the format of `rg --json`
    #[arg(long, group = "output", conflicts_with = "only_matching")]
    pub json: bool,

    /// Order of the files in the output (searches on a single thread)
    #[arg(long, value_name = "KEY", value_enum, overrides_with = "sortr")]
    sort: Option<SortKey>,

    /// Like --sort, in reverse
    #[arg(long, value_name = "KEY", value_enum, overrides_with = "sort")]
    sortr: Option<SortKey>,

    /// Also search in files compressed with gzip or Zstandard
    #[arg(short = 'z', long)]
    pub search_zip: bool,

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
pub enum SortKey {
    /// No order, whichever file is done first
    None,
    Path,
    /// Time of the last change, oldest first
    Modified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Whichever file is done first.
    None,
    Ascending(SortKey),
    Descending(SortKey),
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
    /// Reads the command line and the config file. Exits with a message if the former is wrong.
    pub fn from_command_line() -> Result<Self, Box<dyn Error>> {
        let args = Self::parse();
        let config = if args.no_config { None } else { config::read()? };
        let args = match config {
            Some(config) if !config.options.is_empty() => Self::parse_with(&config)?,
            _ => args,
        };
        Ok(args.with_pattern().unwrap_or_else(|error| error.exit()))
    }

    /// Reads the command line again, preceded by the options from the config file.
    fn parse_with(config: &Config) -> Result<Self, Box<dyn Error>> {
        Self::check(&config.options).map_err(|error| format!("{}: {error}", config.path.display()))?;
        let mut command_line = env::args_os();
        let program = command_line.next();
        let options = config.options.iter().map(OsString::from);
        Self::try_parse_from(program.into_iter().chain(options).chain(command_line)).map_err(|error| {
            let path = config.path.display();
            format!("{error}\nThis includes the options in {path}, which --no-config ignores.").into()
        })
    }

    /// Checks the options of a config file on their own.
    fn check(options: &[String]) -> Result<(), Box<dyn Error>> {
        // If the value of the last option is missing, that option takes `--` for its value.
        let end = ["--", "--end-of-config"];
        let words = ["config"].into_iter().chain(options.iter().map(String::as_str)).chain(end);
        let args = Self::try_parse_from(words)?;
        if !args.patterns.is_empty() || !args.pattern_files.is_empty() || args.files {
            return Err("patterns and --files belong on the command line".into());
        }
        Ok(())
    }

    /// Decides whether the first argument is a pattern or a path.
    fn with_pattern(mut self) -> Result<Self, clap::Error> {
        let Some(argument) = self.first_argument.take() else {
            return Ok(self);
        };
        if self.patterns.is_empty() && self.pattern_files.is_empty() && !self.files {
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
        if self.only_matching && !self.invert_match {
            Part::MatchesOnly
        } else if self.vimgrep {
            Part::LinePerMatch
        } else {
            Part::WholeLine
        }
    }

    pub fn column(&self) -> Column {
        if self.column || self.vimgrep { Column::Shown } else { Column::Hidden }
    }

    pub fn line_numbers(&self) -> LineNumbers {
        if self.no_line_number { LineNumbers::Hidden } else { LineNumbers::Shown }
    }

    pub fn mode(&self) -> Mode {
        if self.files_with_matches {
            Mode::FileNames
        } else if self.count {
            Mode::Count
        } else if self.files_without_match {
            Mode::FileNamesWithoutMatch
        } else if self.files {
            Mode::AllFileNames
        } else if self.json {
            Mode::Json
        } else {
            Mode::Lines
        }
    }

    pub fn compressed(&self) -> Compressed {
        if self.search_zip { Compressed::Unpack } else { Compressed::LeaveAsIs }
    }

    /// Whether the search can start before the whole text is there.
    pub fn can_stream(&self) -> bool {
        !self.multiline && !self.search_zip && !self.heading_context
    }

    pub fn order(&self) -> Order {
        match (self.sort, self.sortr) {
            (None | Some(SortKey::None), None) | (_, Some(SortKey::None)) => Order::None,
            (_, Some(key)) => Order::Descending(key),
            (Some(key), None) => Order::Ascending(key),
        }
    }

    pub fn context(&self) -> Context {
        Context {
            before: self.before_context.unwrap_or(self.context),
            after: self.after_context.unwrap_or(self.context),
        }
    }

    pub fn headings(&self) -> HeadingContext {
        if self.heading_context { HeadingContext::Shown } else { HeadingContext::Hidden }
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
