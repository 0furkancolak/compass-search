//! Formats the matches of one file.

use std::ops::Range;
use std::path::Path;

use regex_automata::Input;
use regex_automata::meta::Regex;

use crate::lines::{Line, MatchingLines};

#[cfg(test)]
mod tests;

/// Printed between groups of lines that are not adjacent, as `grep` does.
pub const GROUP_SEPARATOR: &[u8] = b"--\n";

const MATCH_SEPARATOR: u8 = b':';
const CONTEXT_SEPARATOR: u8 = b'-';

const PATH_STYLE: &[u8] = b"\x1b[35m";
const NUMBER_STYLE: &[u8] = b"\x1b[32m";
const MATCH_STYLE: &[u8] = b"\x1b[1;31m";
const RESET_STYLE: &[u8] = b"\x1b[0m";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    On,
    Off,
}

/// Number of lines to show around each match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub before: usize,
    pub after: usize,
}

impl Context {
    pub fn is_enabled(self) -> bool {
        self.before > 0 || self.after > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineKind {
    Match,
    Context,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub color: Color,
    pub context: Context,
    /// Longest line to print in full, in bytes.
    pub line_limit: Option<usize>,
}

/// Appends the formatted output of one file to a buffer.
pub struct Renderer<'a> {
    pub style: Style,
    pub regex: &'a Regex,
    pub path: &'a Path,
    pub output: &'a mut Vec<u8>,
}

impl Renderer<'_> {
    pub fn file_name(&mut self) {
        self.path_text();
        self.output.push(b'\n');
    }

    pub fn count(&mut self, count: usize) {
        self.path_text();
        self.output.extend_from_slice(format!(":{count}\n").as_bytes());
    }

    /// Writes every matching line together with its context, each line at most once.
    pub fn matching_lines(&mut self, haystack: &[u8]) {
        let mut last_printed: Option<Line> = None;
        for matched in MatchingLines::new(self.regex, haystack) {
            if let Some(last) = last_printed.take() {
                last_printed = Some(self.lines_after(haystack, last, matched.range.start));
            }
            self.lines_before(haystack, &matched, last_printed.as_ref());
            self.line(haystack, &matched, LineKind::Match);
            last_printed = Some(matched);
        }
        if let Some(last) = last_printed {
            self.lines_after(haystack, last, haystack.len());
        }
    }

    /// Writes the context after `last`, stopping before the line at `limit`. Returns the last line written.
    fn lines_after(&mut self, haystack: &[u8], mut last: Line, limit: usize) -> Line {
        for _ in 0..self.style.context.after {
            match last.next(haystack) {
                Some(line) if line.range.start < limit => {
                    self.line(haystack, &line, LineKind::Context);
                    last = line;
                }
                _ => break,
            }
        }
        last
    }

    /// Writes the context before `matched` that has not been printed yet.
    fn lines_before(&mut self, haystack: &[u8], matched: &Line, last_printed: Option<&Line>) {
        let first_unprinted = last_printed.map_or(1, |line| line.number + 1);
        let mut first = matched.clone();
        for _ in 0..self.style.context.before {
            match first.previous(haystack) {
                Some(line) if line.number >= first_unprinted => first = line,
                _ => break,
            }
        }
        if self.style.context.is_enabled() && last_printed.is_some() && first.number > first_unprinted {
            self.output.extend_from_slice(GROUP_SEPARATOR);
        }
        while first.number < matched.number {
            self.line(haystack, &first, LineKind::Context);
            match first.next(haystack) {
                Some(line) => first = line,
                None => break,
            }
        }
    }

    fn line(&mut self, haystack: &[u8], line: &Line, kind: LineKind) {
        let separator = match kind {
            LineKind::Match => MATCH_SEPARATOR,
            LineKind::Context => CONTEXT_SEPARATOR,
        };
        self.path_text();
        self.output.push(separator);
        self.styled(NUMBER_STYLE, line.number.to_string().as_bytes());
        self.output.push(separator);

        let visible = self.visible_part(haystack, line, kind);
        self.omission(visible.start - line.range.start, OmittedSide::Before);
        match (kind, self.style.color) {
            (LineKind::Match, Color::On) => self.highlighted(haystack, line, visible.clone()),
            _ => self.output.extend_from_slice(&haystack[visible.clone()]),
        }
        self.omission(line.range.end - visible.end, OmittedSide::After);
        self.output.push(b'\n');
    }

    /// The part of a line to print: all of it, or a window that shows the first match.
    fn visible_part(&self, haystack: &[u8], line: &Line, kind: LineKind) -> Range<usize> {
        let limit = match self.style.line_limit {
            Some(limit) if line.range.len() > limit => limit,
            _ => return line.range.clone(),
        };
        let focus = match kind {
            LineKind::Match => self
                .regex
                .find(Input::new(haystack).range(line.range.clone()))
                .map_or(line.range.start, |found| found.start()),
            LineKind::Context => line.range.start,
        };
        let lead_in = limit / 4;
        let start = focus.saturating_sub(lead_in).clamp(line.range.start, line.range.end - limit);
        character_start(haystack, start, line.range.start)
            ..character_start(haystack, start + limit, line.range.start)
    }

    fn omission(&mut self, bytes: usize, side: OmittedSide) {
        if bytes == 0 {
            return;
        }
        let note = match side {
            OmittedSide::Before => format!("[{bytes} bytes omitted] "),
            OmittedSide::After => format!(" [{bytes} bytes omitted]"),
        };
        self.output.extend_from_slice(note.as_bytes());
    }

    fn highlighted(&mut self, haystack: &[u8], line: &Line, visible: Range<usize>) {
        let regex = self.regex;
        let mut written = visible.start;
        for found in regex.find_iter(Input::new(haystack).range(line.range.clone())) {
            if found.start() >= visible.end {
                break;
            }
            let start = found.start().max(written);
            let end = found.end().min(visible.end);
            if start >= end {
                continue;
            }
            self.output.extend_from_slice(&haystack[written..start]);
            self.styled(MATCH_STYLE, &haystack[start..end]);
            written = end;
        }
        self.output.extend_from_slice(&haystack[written..visible.end]);
    }

    fn path_text(&mut self) {
        let path = self.path;
        self.styled(PATH_STYLE, path.as_os_str().as_encoded_bytes());
    }

    fn styled(&mut self, style: &[u8], text: &[u8]) {
        match self.style.color {
            Color::On => {
                self.output.extend_from_slice(style);
                self.output.extend_from_slice(text);
                self.output.extend_from_slice(RESET_STYLE);
            }
            Color::Off => self.output.extend_from_slice(text),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum OmittedSide {
    Before,
    After,
}

/// Moves `position` back to the start of the UTF-8 character it falls into.
/// Invalid UTF-8 may have no such start nearby, so the search is bounded.
fn character_start(haystack: &[u8], position: usize, lowest: usize) -> usize {
    const LONGEST_CHARACTER: usize = 4;
    let is_continuation = |byte: &u8| byte & 0b1100_0000 == 0b1000_0000;
    (lowest..=position)
        .rev()
        .take(LONGEST_CHARACTER)
        .find(|&candidate| !haystack.get(candidate).is_some_and(is_continuation))
        .unwrap_or(position)
}
