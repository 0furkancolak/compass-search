//! Formats the matches of one file.

use std::ops::Range;
use std::path::Path;

use crate::context::{self, Context, Event, LineKind};
use crate::lines::Line;
use crate::matches::FileMatches;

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

/// How much of a selected line to print.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    WholeLine,
    MatchesOnly,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub color: Color,
    pub context: Context,
    pub part: Part,
    /// Longest line to print in full, in bytes.
    pub line_limit: Option<usize>,
}

/// Appends the formatted output of one file to a buffer.
pub struct Renderer<'a> {
    pub style: Style,
    pub matches: &'a FileMatches<'a>,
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

    /// Writes the selected lines together with their context. Returns whether there are any.
    pub fn lines(&mut self) -> bool {
        let matches = self.matches;
        context::visit(matches, self.style.context, &mut |event| match event {
            Event::Gap => self.output.extend_from_slice(GROUP_SEPARATOR),
            Event::Line(line, LineKind::Selected) if self.style.part == Part::MatchesOnly => {
                self.matches_on(line);
            }
            Event::Line(line, kind) => self.whole_line(line, kind),
        })
    }

    fn matches_on(&mut self, line: &Line) {
        let haystack = self.matches.haystack;
        for found in self.matches.on_line(line) {
            if !found.is_empty() {
                self.location(line, MATCH_SEPARATOR);
                self.styled(MATCH_STYLE, &haystack[found]);
                self.output.push(b'\n');
            }
        }
    }

    fn whole_line(&mut self, line: &Line, kind: LineKind) {
        self.location(line, if kind == LineKind::Selected { MATCH_SEPARATOR } else { CONTEXT_SEPARATOR });

        let is_too_long = self.style.line_limit.is_some_and(|limit| line.range.len() > limit);
        let needs_matches = kind == LineKind::Selected && (is_too_long || self.style.color == Color::On);
        let found = if needs_matches { self.matches.on_line(line) } else { Vec::new() };

        let visible = self.visible_part(line, found.first());
        self.omission(visible.start - line.range.start, OmittedSide::Before);
        self.highlighted(visible.clone(), &found);
        self.omission(line.range.end - visible.end, OmittedSide::After);
        self.output.push(b'\n');
    }

    /// Writes where a line is: the path and the line number.
    fn location(&mut self, line: &Line, separator: u8) {
        self.path_text();
        self.output.push(separator);
        self.styled(NUMBER_STYLE, line.number.to_string().as_bytes());
        self.output.push(separator);
    }

    /// The part of a line to print: all of it, or a window that shows the first match.
    fn visible_part(&self, line: &Line, first_match: Option<&Range<usize>>) -> Range<usize> {
        let limit = match self.style.line_limit {
            Some(limit) if line.range.len() > limit => limit,
            _ => return line.range.clone(),
        };
        let focus = first_match.map_or(line.range.start, |found| found.start);
        let lead_in = limit / 4;
        let start = focus.saturating_sub(lead_in).clamp(line.range.start, line.range.end - limit);
        let haystack = self.matches.haystack;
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

    /// Writes a part of a line with the matches in it coloured.
    fn highlighted(&mut self, visible: Range<usize>, matches: &[Range<usize>]) {
        let haystack = self.matches.haystack;
        let mut written = visible.start;
        for found in matches {
            let start = found.start.max(written);
            let end = found.end.min(visible.end);
            if start < end {
                self.output.extend_from_slice(&haystack[written..start]);
                self.styled(MATCH_STYLE, &haystack[start..end]);
                written = end;
            }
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
