//! Work done in the background while the user types.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;

use ignore::{DirEntry, WalkState};

use super::app::{Hit, Preview, SearchEnd};
use super::fragment;
use crate::cli::Args;
use crate::lines::Line;
use crate::matches::{Block, Matcher};
use crate::source::{self, Compressed};
use crate::walk;

#[cfg(test)]
mod tests;

/// More would not help anybody and only use memory.
pub const MAX_HITS: usize = 10_000;

const PREVIEW_LINES_AROUND: usize = 150;

/// Hands out tickets of which only the latest is valid.
#[derive(Default)]
pub struct Tickets {
    latest: Arc<AtomicU64>,
}

impl Tickets {
    pub fn next(&mut self) -> Ticket {
        let number = self.latest.fetch_add(1, Ordering::Relaxed) + 1;
        Ticket { latest: Arc::clone(&self.latest), number }
    }

    pub fn cancel(&mut self) {
        self.next();
    }
}

/// Permission to work on something until something newer is wanted.
#[derive(Clone)]
pub struct Ticket {
    latest: Arc<AtomicU64>,
    number: u64,
}

impl Ticket {
    pub fn is_current(&self) -> bool {
        self.latest.load(Ordering::Relaxed) == self.number
    }
}

pub struct Update {
    pub ticket: Ticket,
    pub content: Content,
}

pub enum Content {
    Hits(Vec<Hit>),
    SearchEnd(SearchEnd),
    Preview(Preview),
}

/// Sends the hits of each file as soon as it is searched.
pub fn search(args: &Args, matcher: &Matcher, ticket: &Ticket, updates: &Sender<Update>) {
    let search =
        LiveSearch { args, ticket, updates, hits: AtomicUsize::new(0), skipped: AtomicUsize::new(0) };
    let failure = search.run(matcher).err().map(|error| error.to_string());
    let end = SearchEnd {
        skipped_files: search.skipped.into_inner(),
        is_truncated: search.hits.into_inner() > MAX_HITS,
        failure,
    };
    send(updates, ticket, Content::SearchEnd(end));
}

struct LiveSearch<'a> {
    args: &'a Args,
    ticket: &'a Ticket,
    updates: &'a Sender<Update>,
    /// Number of hits found, including those that were too many.
    hits: AtomicUsize,
    skipped: AtomicUsize,
}

impl LiveSearch<'_> {
    fn run(&self, matcher: &Matcher) -> Result<(), Box<dyn Error>> {
        let current_directory = [PathBuf::from(walk::CURRENT_DIRECTORY)];
        let roots: &[PathBuf] =
            if self.args.paths.is_empty() { &current_directory[..] } else { &self.args.paths };
        for walker in walk::walkers(self.args, roots)? {
            walker.run(|| {
                let matcher = matcher.clone();
                let mut buffer = Vec::new();
                move |entry| {
                    match entry {
                        Ok(entry) => self.visit(&entry, &matcher, &mut buffer),
                        Err(_) => self.skip(),
                    }
                    if self.is_over() { WalkState::Quit } else { WalkState::Continue }
                }
            });
        }
        Ok(())
    }

    fn is_over(&self) -> bool {
        !self.ticket.is_current() || self.hits.load(Ordering::Relaxed) > MAX_HITS
    }

    fn skip(&self) {
        self.skipped.fetch_add(1, Ordering::Relaxed);
    }

    fn visit(&self, entry: &DirEntry, matcher: &Matcher, buffer: &mut Vec<u8>) {
        if self.is_over() || !walk::is_searchable(entry) || !walk::has_wanted_age(self.args, entry) {
            return;
        }
        match source::read_text(entry.path(), self.args.compressed(), buffer) {
            Ok(Some(haystack)) => {
                self.search_text(walk::display_path(self.args, entry.path()), haystack, matcher)
            }
            Ok(None) => {}
            Err(_) => self.skip(),
        }
    }

    fn search_text(&self, path: &Path, haystack: &[u8], matcher: &Matcher) {
        let matches = matcher.search(Block::whole(haystack), 0);
        let mut hits = Vec::new();
        for line in matches.lines() {
            if !self.ticket.is_current() || self.hits.fetch_add(1, Ordering::Relaxed) >= MAX_HITS {
                break;
            }
            hits.push(Hit {
                path: path.to_owned(),
                line_number: line.number,
                text: fragment::excerpt(&haystack[line.range.clone()], &matches.within_line(&line)),
            });
        }
        if !hits.is_empty() {
            send(self.updates, self.ticket, Content::Hits(hits));
        }
    }
}

pub fn load_preview(
    path: &Path,
    line_number: usize,
    compressed: Compressed,
    matcher: &Matcher,
    ticket: &Ticket,
    updates: &Sender<Update>,
) {
    let mut buffer = Vec::new();
    let result = match source::read_text(path, compressed, &mut buffer) {
        Ok(Some(text)) => Ok(preview_lines(text, line_number, matcher)),
        Ok(None) => Err("binary data".to_owned()),
        Err(error) => Err(error.to_string()),
    };
    let first_number = first_preview_line(line_number);
    let preview = Preview { path: path.to_owned(), line_number, first_number, lines: result };
    send(updates, ticket, Content::Preview(preview));
}

fn first_preview_line(line_number: usize) -> usize {
    line_number.saturating_sub(PREVIEW_LINES_AROUND).max(1)
}

fn preview_lines(text: &[u8], line_number: usize, matcher: &Matcher) -> Vec<Vec<fragment::Fragment>> {
    let matches = matcher.search(Block::whole(text), 0);
    let last_number = line_number.saturating_add(PREVIEW_LINES_AROUND);
    std::iter::successors(Line::starting_at(text, 0, 1), |line| line.next(text))
        .skip_while(|line| line.number < first_preview_line(line_number))
        .take_while(|line| line.number <= last_number)
        .map(|line| fragment::whole_line(&text[line.range.clone()], &matches.within_line(&line)))
        .collect()
}

fn send(updates: &Sender<Update>, ticket: &Ticket, content: Content) {
    // Nobody listens any more when the program is about to exit.
    let _ = updates.send(Update { ticket: ticket.clone(), content });
}
