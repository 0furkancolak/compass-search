//! Runs the search on all threads and collects the outcome.

use std::error::Error;
use std::io::{self, Read, Stdout};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use ignore::{DirEntry, WalkState};

use crate::cli::Args;
use crate::file_search::{FileSearch, Format, Mode};
use crate::matches::{Block, Matcher};
use crate::output::{self, Output};
use crate::pattern::{self, PatternError};
use crate::pattern_file;
use crate::render::{GROUP_SEPARATOR, Style};
use crate::report;
use crate::source::{self, ReadError};
use crate::stats::Stats;
use crate::stream::{self, End, Flow};
use crate::walk;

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
    let mut patterns = args.patterns.clone();
    patterns.extend(pattern_file::read_all(&args.pattern_files)?);
    let matcher = matcher(args, &patterns)?;
    let roots = if args.paths.is_empty() { vec![walk::default_root(args)] } else { args.paths.clone() };
    let walkers = walk::walkers(args, &roots)?;
    if args.paths.is_empty() && walk::is_standard_input(&roots[0]) {
        // In a loop such as `while read`, this would silently use up the input of the loop.
        report::error(&"searching standard input (name a path to search files, or - to hide this note)");
    }

    let search = Search::new(args, &roots);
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
        search.write_with(|output| output.write_more(search.stats.summary(started.elapsed()).as_bytes()));
    }
    Ok(search.outcome())
}

/// A line matches if any of `patterns` does.
pub fn matcher(args: &Args, patterns: &[String]) -> Result<Matcher, PatternError> {
    let options = args.pattern_options();
    Ok(Matcher {
        regex: pattern::compile(patterns, options)?,
        reach: options.reach,
        selection: args.selection(),
        line_limit: args.max_count,
        replacement: args.replacement.clone(),
    })
}

/// State shared by all threads.
struct Search<'a> {
    args: &'a Args,
    mode: Mode,
    style: Style,
    /// Whether standard input is all there is to search, so that its output can be written bit by
    /// bit without being mixed with that of other files.
    is_input_only: bool,
    output: Output<Stdout>,
    stats: Stats,
    has_matched: AtomicBool,
    has_failed: AtomicBool,
    /// Set when standard output accepts no more text, so searching on is pointless.
    output_closed: AtomicBool,
}

impl<'a> Search<'a> {
    fn new(args: &'a Args, roots: &[PathBuf]) -> Self {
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
                line_numbers: args.line_numbers(),
                column: args.column(),
                line_limit: args.line_limit(destination),
            },
            is_input_only: matches!(roots, [root] if walk::is_standard_input(root)),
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

    fn format(&self) -> Format<'_> {
        Format {
            mode: self.mode,
            style: self.style,
            links: self.args.hyperlink,
            headings: self.args.headings(),
            stats: self.args.stats.then_some(&self.stats),
        }
    }

    fn finish(&self, file: FileSearch<'_>, output: &mut Vec<u8>) {
        if file.finish(output) {
            self.has_matched.store(true, Ordering::Relaxed);
        }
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
        let name = Path::new(STANDARD_INPUT_NAME);
        let mut input = io::stdin().lock();
        let result = if self.search.is_input_only && self.search.args.can_stream() {
            self.search_stream(&mut input, name)
        } else {
            self.search_whole_input(input, name)
        };
        match result {
            Ok(End::Complete) => WalkState::Continue,
            Ok(End::Binary) => {
                report::error(&format!("{STANDARD_INPUT_NAME}: binary data, skipped"));
                WalkState::Continue
            }
            Err(error) => self.search.skip(name, &error),
        }
    }

    /// Searches lines as they arrive and prints the results at once.
    fn search_stream(&mut self, input: &mut impl Read, name: &Path) -> Result<End, ReadError> {
        let mut start = Vec::new();
        let is_utf8 = loop {
            let is_at_end = stream::read_chunk(input, &mut start)? == 0;
            match source::is_utf8(&start) {
                Some(is_utf8) => break is_utf8,
                None if is_at_end => break true,
                None => {}
            }
        };
        if !is_utf8 {
            return self.search_whole_input(start.chain(input), name);
        }

        let search = self.search;
        let text = &mut self.text;
        let start = source::without_mark(&start).to_vec();
        let mut file = FileSearch::new(&self.matcher, search.format(), name);
        let end = stream::for_each_block(input, start, search.style.context.before, |block| {
            text.clear();
            file.add_block(block, text);
            let is_closed = search.write_with(|output| output.write_more(text)) == WalkState::Quit;
            if is_closed || file.is_finished() { Flow::Stop } else { Flow::Continue }
        });
        text.clear();
        search.finish(file, text);
        search.write_with(|output| output.write_more(text));
        end
    }

    fn search_whole_input(&mut self, input: impl Read, name: &Path) -> Result<End, ReadError> {
        const UNKNOWN_SIZE: u64 = 0;
        let compressed = self.search.args.compressed();
        let text = source::read_text_from(input, UNKNOWN_SIZE, compressed, &mut self.buffer)?;
        let Some(haystack) = text else {
            return Ok(End::Binary);
        };
        print_whole(self.search, &self.matcher, name, haystack, &mut self.text);
        Ok(End::Complete)
    }

    fn list_file(&mut self, entry: &DirEntry) -> WalkState {
        let path = walk::display_path(self.search.args, entry.path());
        print_whole(self.search, &self.matcher, path, b"", &mut self.text)
    }

    fn search_file(&mut self, entry: &DirEntry) -> WalkState {
        match source::read_text(entry.path(), self.search.args.compressed(), &mut self.buffer) {
            Ok(Some(haystack)) => {
                let path = walk::display_path(self.search.args, entry.path());
                print_whole(self.search, &self.matcher, path, haystack, &mut self.text)
            }
            Ok(None) => WalkState::Continue,
            Err(error) => self.search.skip(entry.path(), &error),
        }
    }
}

/// Searches a whole text and prints the results in one piece. `output` is a buffer to be reused.
fn print_whole(
    search: &Search<'_>,
    matcher: &Matcher,
    path: &Path,
    haystack: &[u8],
    output: &mut Vec<u8>,
) -> WalkState {
    output.clear();
    let mut file = FileSearch::new(matcher, search.format(), path);
    file.add_block(Block::whole(haystack), output);
    search.finish(file, output);
    if output.is_empty() {
        return WalkState::Continue;
    }
    search.write_with(|stdout| stdout.write_file(output))
}
