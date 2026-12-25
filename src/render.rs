//! Formats the matches of one file.

use std::ops::Range;
use std::path::Path;

use crate::context::{Context, ContextVisitor, Event, LineKind};
use crate::hyperlink::Hyperlink;
use crate::lines::Line;
use crate::matches::{Matches, ShownLine};

#[cfg(test)]
mod tests;

/// Printed between groups of lines that are not adjacent, as `grep` does.
pub const GROUP_SEPARATOR: &[u8] = b"--\n";

const MATCH_SEPARATOR: u8 = b':';
const CONTEXT_SEPARATOR: u8 = b'-';
/// The same as in `git grep --show-function`.
const HEADING_SEPARATOR: u8 = b'=';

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
    /// The whole line, once for each match on it.
    LinePerMatch,
    MatchesOnly,
}

/// Whether to print where in the line a match starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Shown,
    Hidden,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineNumbers {
    Shown,
    Hidden,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub color: Color,
    pub context: Context,
    pub part: Part,
    pub line_numbers: LineNumbers,
    pub column: Column,
    /// Longest line to print in full, in bytes.
    pub line_limit: Option<usize>,
}

/// Appends the formatted output about one block to a buffer.
pub struct Renderer<'a> {
    pub style: Style,
    pub matches: &'a Matches<'a>,
    pub path: &'a Path,
    pub link: Option<&'a Hyperlink>,
    pub output: &'a mut Vec<u8>,
}

impl Renderer<'_> {
    /// Writes the selected lines together with their context. Returns how many were selected.
    pub fn lines(&mut self, context: &mut ContextVisitor) -> usize {
        context.visit(self.matches, &mut |event| match event {
            Event::Gap => self.output.extend_from_slice(GROUP_SEPARATOR),
            Event::Line(line, LineKind::Context) => self.unselected_line(line, CONTEXT_SEPARATOR),
            Event::Line(line, LineKind::Heading) => self.unselected_line(line, HEADING_SEPARATOR),
            Event::Line(line, LineKind::Selected) => match self.style.part {
                Part::WholeLine => self.selected_line(line),
                Part::LinePerMatch => self.line_per_match(line),
                Part::MatchesOnly => self.matches_only(line),
            },
        })
    }

    fn unselected_line(&mut self, line: &Line, separator: u8) {
        let text = &self.matches.block.haystack[line.range.clone()];
        self.location(line, separator, None);
        self.text(text, &[], 0);
    }

    fn selected_line(&mut self, line: &Line) {
        let is_too_long = self.style.line_limit.is_some_and(|limit| line.range.len() > limit);
        let needs_matches =
            is_too_long || self.style.color == Color::On || self.style.column == Column::Shown;
        if !needs_matches && !self.matches.replaces() {
            // The usual case when the output goes to another program.
            self.location(line, MATCH_SEPARATOR, None);
            self.text(&self.matches.block.haystack[line.range.clone()], &[], 0);
            return;
        }
        let shown = self.matches.shown_line(line);
        let first_match = shown.matches.first().map(|found| found.start);
        self.location(line, MATCH_SEPARATOR, first_match);
        self.text(&shown.text, &shown.matches, first_match.unwrap_or(0));
    }

    fn line_per_match(&mut self, line: &Line) {
        let shown = self.matches.shown_line(line);
        if shown.matches.is_empty() {
            self.selected_line(line);
        }
        for found in &shown.matches {
            self.location(line, MATCH_SEPARATOR, Some(found.start));
            self.text(&shown.text, std::slice::from_ref(found), found.start);
        }
    }

    fn matches_only(&mut self, line: &Line) {
        let ShownLine { text, matches } = self.matches.shown_line(line);
        let originals = self.matches.on_line(line);
        for (found, _) in matches.into_iter().zip(originals).filter(|(_, original)| !original.is_empty()) {
            self.location(line, MATCH_SEPARATOR, Some(found.start));
            self.styled(MATCH_STYLE, &text[found]);
            self.output.push(b'\n');
        }
    }

    /// Writes where a line is: the path and, if wanted, the line number and the column of a match.
    fn location(&mut self, line: &Line, separator: u8, match_start: Option<usize>) {
        self.path_text();
        self.output.push(separator);
        if self.style.line_numbers == LineNumbers::Shown {
            self.styled(NUMBER_STYLE, line.number.to_string().as_bytes());
            self.output.push(separator);
        }
        if let (Column::Shown, Some(start)) = (self.style.column, match_start) {
            self.output.extend_from_slice((start + 1).to_string().as_bytes());
            self.output.push(separator);
        }
    }

    /// Writes the text of a line. If it is too long, only the part around `focus` is shown.
    fn text(&mut self, text: &[u8], matches: &[Range<usize>], focus: usize) {
        let visible = self.visible_part(text, focus);
        self.omission(visible.start, OmittedSide::Before);
        self.highlighted(text, visible.clone(), matches);
        self.omission(text.len() - visible.end, OmittedSide::After);
        self.output.push(b'\n');
    }

    fn visible_part(&self, text: &[u8], focus: usize) -> Range<usize> {
        let limit = match self.style.line_limit {
            Some(limit) if text.len() > limit => limit,
            _ => return 0..text.len(),
        };
        let lead_in = limit / 4;
        let start = focus.saturating_sub(lead_in).min(text.len() - limit);
        character_start(text, start)..character_start(text, start + limit)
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
    fn highlighted(&mut self, text: &[u8], visible: Range<usize>, matches: &[Range<usize>]) {
        let mut written = visible.start;
        for found in matches {
            let start = found.start.max(written);
            let end = found.end.min(visible.end);
            if start < end {
                self.output.extend_from_slice(&text[written..start]);
                self.styled(MATCH_STYLE, &text[start..end]);
                written = end;
            }
        }
        self.output.extend_from_slice(&text[written..visible.end]);
    }

    fn path_text(&mut self) {
        self.style.path(self.path, self.link, self.output);
    }

    fn styled(&mut self, code: &[u8], text: &[u8]) {
        self.style.styled(code, text, self.output);
    }
}

impl Style {
    pub fn path(&self, path: &Path, link: Option<&Hyperlink>, output: &mut Vec<u8>) {
        let path = path.as_os_str().as_encoded_bytes();
        output.extend_from_slice(link.map_or(b"", |link| link.opening.as_bytes()));
        self.styled(PATH_STYLE, path, output);
        output.extend_from_slice(link.map_or(b"", |link| link.closing.as_bytes()));
    }

    fn styled(&self, code: &[u8], text: &[u8], output: &mut Vec<u8>) {
        match self.color {
            Color::On => {
                output.extend_from_slice(code);
                output.extend_from_slice(text);
                output.extend_from_slice(RESET_STYLE);
            }
            Color::Off => output.extend_from_slice(text),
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
pub fn character_start(text: &[u8], position: usize) -> usize {
    const LONGEST_CHARACTER: usize = 4;
    let is_continuation = |byte: &u8| byte & 0b1100_0000 == 0b1000_0000;
    (0..=position)
        .rev()
        .take(LONGEST_CHARACTER)
        .find(|&candidate| !text.get(candidate).is_some_and(is_continuation))
        .unwrap_or(position)
}
