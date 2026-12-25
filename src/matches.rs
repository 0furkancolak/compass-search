//! Finds the selected lines of a file, and the matches on them.

use std::borrow::Cow;
use std::iter::Peekable;
use std::ops::Range;

use memchr::memchr_iter;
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
    /// Shown in place of each match. May refer to capture groups, e.g. `$1` or `${name}`.
    pub replacement: Option<String>,
}

/// Some whole lines of a text.
#[derive(Clone, Copy, Debug)]
pub struct Block<'a> {
    pub haystack: &'a [u8],
    /// The lines before this position were searched with an earlier block.
    pub searched: usize,
    /// Number of the first line of the block.
    pub first_number: usize,
    /// Position of the block in the whole text.
    pub offset: usize,
}

impl<'a> Block<'a> {
    pub fn whole(haystack: &'a [u8]) -> Self {
        Self { haystack, searched: 0, first_number: 1, offset: 0 }
    }

    pub fn first_line(&self) -> Option<Line> {
        Line::starting_at(self.haystack, 0, self.first_number)
    }

    fn first_unsearched_line(&self) -> Option<Line> {
        let number = self.first_number + memchr_iter(b'\n', &self.haystack[..self.searched]).count();
        Line::starting_at(self.haystack, self.searched, number)
    }
}

/// The text to show for a line, with the matches in it.
pub struct ShownLine<'a> {
    pub text: Cow<'a, [u8]>,
    /// Relative to the start of the text.
    pub matches: Vec<Range<usize>>,
}

/// The result of applying a matcher to a block.
pub struct Matches<'a> {
    matcher: &'a Matcher,
    pub block: Block<'a>,
    /// The most lines to select in this block.
    line_limit: usize,
    /// Matches that can span lines. They have to be found in one pass over the whole file,
    /// while others are found when their line is asked for.
    spanning: Vec<Range<usize>>,
}

impl Matcher {
    /// Prepares a search of the lines in a block that are not searched yet.
    /// `selected_count` is the number of lines selected in earlier blocks.
    pub fn search<'a>(&'a self, block: Block<'a>, selected_count: usize) -> Matches<'a> {
        let spanning = match self.reach {
            Reach::SingleLine => Vec::new(),
            Reach::MultiLine => self.regex.find_iter(block.haystack).map(|found| found.range()).collect(),
        };
        let line_limit = self.line_limit.map_or(usize::MAX, |limit| limit.saturating_sub(selected_count));
        Matches { matcher: self, block, line_limit, spanning }
    }
}

impl<'a> Matches<'a> {
    /// The selected lines, in order.
    pub fn lines(&self) -> Box<dyn Iterator<Item = Line> + 'a> {
        let haystack = self.block.haystack;
        let first = self.block.first_unsearched_line();
        let matching: Box<dyn Iterator<Item = Line> + 'a> = match self.matcher.reach {
            Reach::SingleLine => {
                Box::new(MatchingLines::starting_at(&self.matcher.regex, haystack, first.clone()))
            }
            Reach::MultiLine => Box::new(touched_lines(haystack, &self.spanning).into_iter()),
        };
        let selected = match self.matcher.selection {
            Selection::Matching => matching,
            Selection::NotMatching => {
                Box::new(OtherLines { haystack, excluded: matching.peekable(), next: first })
            }
        };
        Box::new(selected.take(self.line_limit))
    }

    pub fn replaces(&self) -> bool {
        self.matcher.replacement.is_some()
    }

    /// A selected line with its matches, which are replaced if the user asks for it.
    pub fn shown_line(&self, line: &Line) -> ShownLine<'a> {
        if let Some(replacement) = &self.matcher.replacement {
            return self.replaced_line(line, replacement);
        }
        let start = line.range.start;
        let relative = |found: Range<usize>| found.start - start..found.end - start;
        ShownLine {
            text: Cow::Borrowed(&self.block.haystack[line.range.clone()]),
            matches: self.on_line(line).into_iter().map(relative).collect(),
        }
    }

    fn replaced_line(&self, line: &Line, replacement: &str) -> ShownLine<'a> {
        let mut text = Vec::with_capacity(line.range.len());
        let mut matches = Vec::new();
        let mut copied = line.range.start;
        let input = Input::new(self.block.haystack).range(line.range.clone());
        for captures in self.matcher.regex.captures_iter(input) {
            let Some(found) = captures.get_match() else { continue };
            text.extend_from_slice(&self.block.haystack[copied..found.start()]);
            let start = text.len();
            captures.interpolate_bytes_into(self.block.haystack, replacement.as_bytes(), &mut text);
            matches.push(start..text.len());
            copied = found.end();
        }
        text.extend_from_slice(&self.block.haystack[copied..line.range.end]);
        ShownLine { text: Cow::Owned(text), matches }
    }

    /// The matches on a line, counted from its start.
    pub fn within_line(&self, line: &Line) -> Vec<Range<usize>> {
        let start = line.range.start;
        self.on_line(line).into_iter().map(|found| found.start - start..found.end - start).collect()
    }

    /// The matches on a line. A match that spans lines is cut to the part on this one.
    pub fn on_line(&self, line: &Line) -> Vec<Range<usize>> {
        match self.matcher.reach {
            Reach::SingleLine => {
                let input = Input::new(self.block.haystack).range(line.range.clone());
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
