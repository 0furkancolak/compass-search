//! Text that is safe to show on the screen, with the matches marked.

use std::ops::Range;

use crate::render;

#[cfg(test)]
mod tests;

const TAB: &str = "    ";
const MAX_BYTES: usize = 400;
/// If the first match starts later than this, the text before it is shortened to `LEAD_IN`.
const MAX_LEAD_IN: usize = 60;
const LEAD_IN: usize = 20;

/// A piece of a line that is either a match or contains none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment {
    pub text: String,
    pub is_match: bool,
}

/// Splits a whole line, up to a reasonable length.
pub fn whole_line(line: &[u8], matches: &[Range<usize>]) -> Vec<Fragment> {
    split(line, 0..line.len().min(MAX_BYTES), matches)
}

/// Splits the part of a line that says most about its first match.
pub fn excerpt(line: &[u8], matches: &[Range<usize>]) -> Vec<Fragment> {
    let indentation = line.len() - line.trim_ascii_start().len();
    let first_match = matches.first().map_or(0, |found| found.start);
    let start = if first_match > indentation + MAX_LEAD_IN { first_match - LEAD_IN } else { indentation };
    split(line, start..line.len().min(start + MAX_BYTES), matches)
}

fn split(line: &[u8], visible: Range<usize>, matches: &[Range<usize>]) -> Vec<Fragment> {
    let visible = render::character_start(line, visible.start)..render::character_start(line, visible.end);
    let mut fragments = Vec::new();
    let mut add = |range: Range<usize>, is_match| {
        if !range.is_empty() {
            fragments.push(Fragment { text: printable(&line[range]), is_match });
        }
    };
    let mut position = visible.start;
    for found in matches {
        let start = found.start.clamp(position, visible.end);
        let end = found.end.clamp(start, visible.end);
        add(position..start, false);
        add(start..end, true);
        position = end;
    }
    add(position..visible.end, false);
    fragments
}

/// Control characters could move the cursor or change the terminal.
pub fn printable(text: &[u8]) -> String {
    let mut printable = String::with_capacity(text.len());
    for character in String::from_utf8_lossy(text).chars() {
        match character {
            '\t' => printable.push_str(TAB),
            '\r' => {}
            _ if character.is_control() => printable.push(char::REPLACEMENT_CHARACTER),
            _ => printable.push(character),
        }
    }
    printable
}
