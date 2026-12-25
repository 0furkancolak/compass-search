//! Runs the search on all threads and collects the outcome.

use std::error::Error;
use std::io::{self, Stdout};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use ignore::{DirEntry, WalkState};

use crate::cli::Args;
use crate::hyperlink::Hyperlink;
use crate::json;
use crate::matches::{FileMatches, Matcher};
use crate::output::{self, Output};
use crate::pattern;
use crate::pattern_file;
use crate::render::{Color, GROUP_SEPARATOR, Renderer, Style};
use crate::report;
use crate::source::{self, ReadError};
use crate::stats::Stats;
use crate::walk;

/// What to print about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Lines,
    Count,
    FileNames,
    FileNamesWithoutMatch,
    /// The files are not even opened.
    AllFileNames,
    Json,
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

/// How standard input is called in the output, as in `rg`.
const STANDARD_INPUT_NAME: &str = "<stdin>";

pub fn run(args: &Args) -> Result<Outcome, Box<dyn Error>> {
    let started = Instant::now();
    let options = args.pattern_options();
    let mut patterns = args.patterns.clone();
    patterns.extend(pattern_file::read_all(&args.pattern_files)?);
    let matcher = Matcher {
        regex: pattern::compile(&patterns, options)?,
        reach: options.reach,
        selection: args.selection(),
        line_limit: args.max_count,
        replacement: args.replacement.clone(),
    };
    let roots = if args.paths.is_empty() { vec![walk::default_root(args)] } else { args.paths.clone() };
    let walkers = walk::walkers(args, &roots)?;
    if args.paths.is_empty() && walk::is_standard_input(&roots[0]) {
        // In a loop such as `while read`, this would silently use up the input of the loop.
        report::error(&"searching standard input (name a path to search files, or - to hide this note)");
    }

    let search = Search::new(args);
    for walker in walkers {
        walker.run(|| {
            let mut worker =
                Worker { search: &search, matcher: matcher.clone(), buffer: Vec::new(), text: Vec::new() };
            move |entry| worker.visit(entry)
        });
        if search.output_closed.load(Ordering::Relaxed) {
            break;
        }
    }
    if args.stats && !search.output_closed.load(Ordering::Relaxed) {
        search.write_with(|output| output.write_end(search.stats.summary(started.elapsed()).as_bytes()));
    }
    Ok(search.outcome())
}

/// State shared by all threads.
struct Search<'a> {
    args: &'a Args,
    mode: Mode,
    style: Style,
    output: Output<Stdout>,
    stats: Stats,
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
                part: args.part(),
                column: args.column(),
                line_limit: args.line_limit(destination),
            },
            output: Output::new(io::stdout(), if has_groups { GROUP_SEPARATOR } else { b"" }),
            stats: Stats::default(),
            has_matched: AtomicBool::new(false),
            has_failed: AtomicBool::new(false),
            output_closed: AtomicBool::new(false),
        }
    }

    fn fail(&self, message: &str) {
        report::error(&message);
        self.has_failed.store(true, Ordering::Relaxed);
    }

    /// Reports a file that cannot be searched and goes on with the others.
    fn skip(&self, path: &Path, error: &ReadError) -> WalkState {
        self.fail(&format!("{}: {error}", path.display()));
        WalkState::Continue
    }

    /// Prints what was found in one file. `text` is a buffer to be reused.
    fn print(&self, matches: &FileMatches<'_>, path: &Path, text: &mut Vec<u8>) -> WalkState {
        text.clear();
        if self.args.stats {
            self.stats.add_file(matches);
        }
        let renderer = Renderer { style: self.style, matches, path, link: self.link(path), output: text };
        if render_file(renderer, self.mode) {
            self.has_matched.store(true, Ordering::Relaxed);
        }
        if text.is_empty() { WalkState::Continue } else { self.write(text) }
    }

    fn link(&self, path: &Path) -> Option<Hyperlink> {
        if self.args.hyperlink && self.style.color == Color::On { Hyperlink::to_file(path) } else { None }
    }

    fn write(&self, text: &[u8]) -> WalkState {
        self.write_with(|output| output.write_file(text))
    }

    fn write_with(&self, write: impl FnOnce(&Output<Stdout>) -> io::Result<()>) -> WalkState {
        let Err(error) = write(&self.output) else {
            return WalkState::Continue;
        };
        self.output_closed.store(true, Ordering::Relaxed);
        // A broken pipe is no failure: the reader, for example `head`, has seen enough.
        if error.kind() != io::ErrorKind::BrokenPipe {
            self.fail(&format!("standard output: {error}"));
        }
        WalkState::Quit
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
    matcher: Matcher,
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
            return self.search_standard_input();
        }
        if let Some(broken_ignore_file) = entry.error() {
            report::error(broken_ignore_file);
        }
        if !walk::is_searchable(&entry) || !walk::has_wanted_age(self.search.args, &entry) {
            return WalkState::Continue;
        }
        if self.search.mode == Mode::AllFileNames { self.list_file(&entry) } else { self.search_file(&entry) }
    }

    fn search_standard_input(&mut self) -> WalkState {
        const UNKNOWN_SIZE: u64 = 0;
        let name = Path::new(STANDARD_INPUT_NAME);
        match source::read_text_from(
            io::stdin().lock(),
            UNKNOWN_SIZE,
            self.search.args.compressed(),
            &mut self.buffer,
        ) {
            Ok(Some(haystack)) => {
                let matches = self.matcher.search(haystack);
                self.search.print(&matches, name, &mut self.text)
            }
            Ok(None) => {
                report::error(&format!("{STANDARD_INPUT_NAME}: binary data, skipped"));
                WalkState::Continue
            }
            Err(error) => self.search.skip(name, &error),
        }
    }

    fn list_file(&mut self, entry: &DirEntry) -> WalkState {
        let path = walk::display_path(self.search.args, entry.path());
        self.search.print(&self.matcher.search(b""), path, &mut self.text)
    }

    fn search_file(&mut self, entry: &DirEntry) -> WalkState {
        match source::read_text(entry.path(), self.search.args.compressed(), &mut self.buffer) {
            Ok(Some(haystack)) => {
                let matches = self.matcher.search(haystack);
                let path = walk::display_path(self.search.args, entry.path());
                self.search.print(&matches, path, &mut self.text)
            }
            Ok(None) => WalkState::Continue,
            Err(error) => self.search.skip(entry.path(), &error),
        }
    }
}

/// Appends the output about one file. Returns whether any line was selected, which is not the same
/// as having output: an empty match has no matching part to print.
fn render_file(mut renderer: Renderer<'_>, mode: Mode) -> bool {
    match mode {
        Mode::Lines => renderer.lines(),
        Mode::Json => {
            json::write_file(renderer.matches, renderer.style.context, renderer.path, renderer.output)
        }
        Mode::Count => {
            let count = renderer.matches.lines().count();
            if count > 0 {
                renderer.count(count);
            }
            count > 0
        }
        Mode::FileNames | Mode::FileNamesWithoutMatch | Mode::AllFileNames => {
            let has_match = || renderer.matches.lines().next().is_some();
            let is_wanted = match mode {
                Mode::FileNames => has_match(),
                Mode::FileNamesWithoutMatch => !has_match(),
                _ => true,
            };
            if is_wanted {
                renderer.file_name();
            }
            is_wanted
        }
    }
}
