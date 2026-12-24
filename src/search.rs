//! Runs the search on all threads and collects the outcome.

use std::error::Error;
use std::io::{self, Stdout};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use ignore::{DirEntry, WalkState};
use regex_automata::meta::Regex;

use crate::cli::Args;
use crate::lines::MatchingLines;
use crate::output::{self, Output};
use crate::pattern;
use crate::render::{GROUP_SEPARATOR, Renderer, Style};
use crate::report;
use crate::source;
use crate::stdin;
use crate::walk;

/// What to print about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Lines,
    Count,
    FileNames,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Matched,
    NothingMatched,
    Failed,
}

impl Outcome {
    /// The same exit codes as `grep`.
    pub fn exit_code(self) -> ExitCode {
        ExitCode::from(match self {
            Self::Matched => 0,
            Self::NothingMatched => 1,
            Self::Failed => 2,
        })
    }
}

pub fn run(args: &Args, pattern: &str) -> Result<Outcome, Box<dyn Error>> {
    let regex = pattern::compile(pattern, args.syntax(), args.case_mode())?;
    let walkers = walk::walkers(args)?;
    let search = Search::new(args);
    // Only a warning: loops and CI jobs often leave an unrelated pipe or file on standard input.
    if args.paths.is_empty() && stdin::is_redirected() {
        report::error(
            &"warning: standard input is not read, searching the current directory (name a path to hide this)",
        );
    }
    for walker in walkers {
        walker.run(|| {
            let mut worker =
                Worker { search: &search, regex: regex.clone(), buffer: Vec::new(), text: Vec::new() };
            Box::new(move |entry| worker.visit(entry))
        });
        if search.output_closed.load(Ordering::Relaxed) {
            break;
        }
    }
    Ok(search.outcome())
}

/// State shared by all threads.
struct Search<'a> {
    args: &'a Args,
    mode: Mode,
    style: Style,
    output: Output<Stdout>,
    has_matched: AtomicBool,
    has_failed: AtomicBool,
    /// Set when standard output accepts no more text, so searching on is pointless.
    output_closed: AtomicBool,
}

impl<'a> Search<'a> {
    fn new(args: &'a Args) -> Self {
        let destination = output::stdout_destination();
        let context = args.context();
        let mode = args.mode();
        let has_groups = mode == Mode::Lines && context.is_enabled();
        Self {
            args,
            mode,
            style: Style {
                color: args.color(destination),
                context,
                line_limit: args.line_limit(destination),
            },
            output: Output::new(io::stdout(), if has_groups { GROUP_SEPARATOR } else { b"" }),
            has_matched: AtomicBool::new(false),
            has_failed: AtomicBool::new(false),
            output_closed: AtomicBool::new(false),
        }
    }

    fn fail(&self, message: &str) {
        report::error(&message);
        self.has_failed.store(true, Ordering::Relaxed);
    }

    fn outcome(&self) -> Outcome {
        if self.has_failed.load(Ordering::Relaxed) {
            Outcome::Failed
        } else if self.has_matched.load(Ordering::Relaxed) {
            Outcome::Matched
        } else {
            Outcome::NothingMatched
        }
    }
}

/// One search thread. Its buffers are reused from file to file.
struct Worker<'a> {
    search: &'a Search<'a>,
    /// Each thread has its own copy, because a shared one makes threads wait for its scratch space.
    regex: Regex,
    buffer: Vec<u8>,
    text: Vec<u8>,
}

impl Worker<'_> {
    fn visit(&mut self, entry: Result<DirEntry, ignore::Error>) -> WalkState {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                self.search.fail(&error.to_string());
                return WalkState::Continue;
            }
        };
        if entry.is_stdin() {
            self.search.fail("-: searching standard input is not supported (use ./- for a file named -)");
            return WalkState::Continue;
        }
        if let Some(broken_ignore_file) = entry.error() {
            report::error(broken_ignore_file);
        }
        if walk::is_searchable(&entry) { self.search_file(&entry) } else { WalkState::Continue }
    }

    fn search_file(&mut self, entry: &DirEntry) -> WalkState {
        match source::read_text(entry.path(), &mut self.buffer) {
            Ok(Some(haystack)) => {
                self.text.clear();
                let renderer = Renderer {
                    style: self.search.style,
                    regex: &self.regex,
                    path: walk::display_path(self.search.args, entry.path()),
                    output: &mut self.text,
                };
                render_file(renderer, self.search.mode, haystack);
            }
            Ok(None) => return WalkState::Continue,
            Err(error) => {
                self.search.fail(&format!("{}: {error}", entry.path().display()));
                return WalkState::Continue;
            }
        }
        if self.text.is_empty() { WalkState::Continue } else { self.write_text() }
    }

    fn write_text(&self) -> WalkState {
        self.search.has_matched.store(true, Ordering::Relaxed);
        let Err(error) = self.search.output.write_file(&self.text) else {
            return WalkState::Continue;
        };
        self.search.output_closed.store(true, Ordering::Relaxed);
        // A broken pipe is no failure: the reader, for example `head`, has seen enough.
        if error.kind() != io::ErrorKind::BrokenPipe {
            self.search.fail(&format!("standard output: {error}"));
        }
        WalkState::Quit
    }
}

/// Leaves the output empty when nothing matches.
fn render_file(mut renderer: Renderer<'_>, mode: Mode, haystack: &[u8]) {
    let mut lines = MatchingLines::new(renderer.regex, haystack);
    match mode {
        Mode::Lines => renderer.matching_lines(haystack),
        Mode::Count => match lines.count() {
            0 => {}
            count => renderer.count(count),
        },
        Mode::FileNames => {
            if lines.next().is_some() {
                renderer.file_name();
            }
        }
    }
}
