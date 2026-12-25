//! Finds matching lines in a buffer and moves between neighbouring lines.

use std::ops::Range;

use memchr::{memchr, memchr_iter, memrchr};
use regex_automata::Input;
use regex_automata::meta::Regex;

#[cfg(test)]
mod tests;

/// A line of the buffer, without its line break.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Counted from 1.
    pub number: usize,
    pub range: Range<usize>,
}

impl Line {
    /// The line starting at `start`, or `None` at the end of the buffer.
    pub fn starting_at(haystack: &[u8], start: usize, number: usize) -> Option<Self> {
        (start < haystack.len()).then(|| Self { number, range: start..line_end(haystack, start) })
    }

    pub fn next(&self, haystack: &[u8]) -> Option<Self> {
        Self::starting_at(haystack, self.range.end + 1, self.number + 1)
    }

    pub fn previous(&self, haystack: &[u8]) -> Option<Self> {
        let end = self.range.start.checked_sub(1)?;
        Some(Self { number: self.number - 1, range: line_start(haystack, end)..end })
    }
}

fn line_start(haystack: &[u8], position: usize) -> usize {
    memrchr(b'\n', &haystack[..position]).map_or(0, |line_break| line_break + 1)
}

fn line_end(haystack: &[u8], position: usize) -> usize {
    memchr(b'\n', &haystack[position..]).map_or(haystack.len(), |offset| position + offset)
}

/// Iterates over the lines that contain a match.
pub struct MatchingLines<'a> {
    regex: &'a Regex,
    haystack: &'a [u8],
    /// Start of the first line not examined yet, and its number.
    position: usize,
    number: usize,
}

impl<'a> MatchingLines<'a> {
    /// `first` is the line to start with, or `None` if there is nothing to search.
    pub fn starting_at(regex: &'a Regex, haystack: &'a [u8], first: Option<Line>) -> Self {
        let (position, number) = first.map_or((haystack.len(), 0), |line| (line.range.start, line.number));
        Self { regex, haystack, position, number }
    }
}

impl Iterator for MatchingLines<'_> {
    type Item = Line;

    fn next(&mut self) -> Option<Line> {
        if self.position >= self.haystack.len() {
            return None;
        }
        let found = self.regex.find(Input::new(self.haystack).range(self.position..))?;
        let start = line_start(self.haystack, found.start());
        self.number += memchr_iter(b'\n', &self.haystack[self.position..start]).count();

        // An empty match after the final line break is not on any line.
        let line = Line::starting_at(self.haystack, start, self.number)?;
        self.position = line.range.end + 1;
        self.number += 1;
        Some(line)
    }
}
