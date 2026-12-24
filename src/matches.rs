//! Finds the selected lines of a file, and the matches on them.

use std::iter::Peekable;
use std::ops::Range;

use regex_automata::Input;
use regex_automata::meta::Regex;

use crate::lines::{Line, MatchingLines};
use crate::pattern::Reach;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Matching,
    NotMatching,
}

/// What to look for. Each thread has its own copy, because threads that share a regex wait for
/// each other to use its scratch space.
#[derive(Clone, Debug)]
pub struct Matcher {
    pub regex: Regex,
    pub reach: Reach,
    pub selection: Selection,
    /// The most lines to select in one file.
    pub line_limit: Option<usize>,
}

/// The result of applying a matcher to one file.
pub struct FileMatches<'a> {
    matcher: &'a Matcher,
    pub haystack: &'a [u8],
    /// Matches that can span lines. They have to be found in one pass over the whole file,
    /// while others are found when their line is asked for.
    spanning: Vec<Range<usize>>,
}

impl Matcher {
    pub fn search<'a>(&'a self, haystack: &'a [u8]) -> FileMatches<'a> {
        let spanning = match self.reach {
            Reach::SingleLine => Vec::new(),
            Reach::MultiLine => self.regex.find_iter(haystack).map(|found| found.range()).collect(),
        };
        FileMatches { matcher: self, haystack, spanning }
    }
}

impl<'a> FileMatches<'a> {
    /// The selected lines, in order.
    pub fn lines(&self) -> Box<dyn Iterator<Item = Line> + 'a> {
        let matching: Box<dyn Iterator<Item = Line> + 'a> = match self.matcher.reach {
            Reach::SingleLine => Box::new(MatchingLines::new(&self.matcher.regex, self.haystack)),
            Reach::MultiLine => Box::new(touched_lines(self.haystack, &self.spanning).into_iter()),
        };
        let selected = match self.matcher.selection {
            Selection::Matching => matching,
            Selection::NotMatching => Box::new(OtherLines::new(self.haystack, matching)),
        };
        Box::new(selected.take(self.matcher.line_limit.unwrap_or(usize::MAX)))
    }

    /// The matches on a line. A match that spans lines is cut to the part on this one.
    pub fn on_line(&self, line: &Line) -> Vec<Range<usize>> {
        match self.matcher.reach {
            Reach::SingleLine => {
                let input = Input::new(self.haystack).range(line.range.clone());
                self.matcher.regex.find_iter(input).map(|found| found.range()).collect()
            }
            Reach::MultiLine => {
                let first = self.spanning.partition_point(|span| span.end < line.range.start);
                self.spanning[first..]
                    .iter()
                    .take_while(|span| span.start <= line.range.end)
                    .map(|span| span.start.max(line.range.start)..span.end.min(line.range.end))
                    .collect()
            }
        }
    }
}

/// The lines that contain at least a part of a span. The spans are in order.
fn touched_lines(haystack: &[u8], spans: &[Range<usize>]) -> Vec<Line> {
    let mut touched = Vec::new();
    let mut next = Line::starting_at(haystack, 0, 1);
    for span in spans {
        // An empty span touches the line it is on.
        let end = span.end.max(span.start + 1);
        while let Some(line) = next.take_if(|line| line.range.start < end) {
            next = line.next(haystack);
            if line.range.end >= span.start {
                touched.push(line);
            }
        }
    }
    touched
}

/// Iterates over all lines except the given ones.
struct OtherLines<'a, I: Iterator<Item = Line>> {
    haystack: &'a [u8],
    excluded: Peekable<I>,
    next: Option<Line>,
}

impl<'a, I: Iterator<Item = Line>> OtherLines<'a, I> {
    fn new(haystack: &'a [u8], excluded: I) -> Self {
        Self { haystack, excluded: excluded.peekable(), next: Line::starting_at(haystack, 0, 1) }
    }
}

impl<I: Iterator<Item = Line>> Iterator for OtherLines<'_, I> {
    type Item = Line;

    fn next(&mut self) -> Option<Line> {
        loop {
            let line = self.next.take()?;
            self.next = line.next(self.haystack);
            if self.excluded.next_if_eq(&line).is_none() {
                return Some(line);
            }
        }
    }
}
