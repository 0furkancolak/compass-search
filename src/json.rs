//! Output for other programs: one JSON message per line, in the format of `rg --json`.

use std::ops::Range;
use std::path::Path;

use crate::context::{ContextVisitor, Event, LineKind};
use crate::lines::Line;
use crate::matches::Matches;

#[cfg(test)]
mod tests;

/// Appends the messages about the lines of one block, preceded by the start message if this is the
/// first block with a selected line. Returns how many lines were selected.
pub fn write_block(
    matches: &Matches<'_>,
    context: &mut ContextVisitor,
    path: &Path,
    is_first: bool,
    output: &mut Vec<u8>,
) -> usize {
    let path = path_value(path);
    let mut messages = String::new();
    let selected_count = context.visit(matches, &mut |event| {
        if let Event::Line(line, kind) = event {
            messages.push_str(&line_message(matches, line, kind, &path));
        }
    });
    if is_first && selected_count > 0 {
        let begin = format!("{{\"type\":\"begin\",\"data\":{{\"path\":{path}}}}}\n");
        output.extend_from_slice(begin.as_bytes());
    }
    output.extend_from_slice(messages.as_bytes());
    selected_count
}

pub fn write_end(path: &Path, output: &mut Vec<u8>) {
    let path = path_value(path);
    let end = format!("{{\"type\":\"end\",\"data\":{{\"path\":{path},\"binary_offset\":null}}}}\n");
    output.extend_from_slice(end.as_bytes());
}

fn path_value(path: &Path) -> String {
    text_or_bytes(path.as_os_str().as_encoded_bytes())
}

fn line_message(matches: &Matches<'_>, line: &Line, kind: LineKind, path: &str) -> String {
    let kind = match kind {
        LineKind::Selected => "match",
        LineKind::Context | LineKind::Heading => "context",
    };
    let start = line.range.start;
    let end_with_line_break = (line.range.end + 1).min(matches.block.haystack.len());
    let text = text_or_bytes(&matches.block.haystack[start..end_with_line_break]);
    let submatches: Vec<_> = matches
        .on_line(line)
        .into_iter()
        .map(|found| submatch(matches.block.haystack, found, start))
        .collect();
    format!(
        "{{\"type\":\"{kind}\",\"data\":{{\"path\":{path},\"lines\":{text},\"line_number\":{number},\
         \"absolute_offset\":{offset},\"submatches\":[{submatches}]}}}}\n",
        number = line.number,
        offset = matches.block.offset + start,
        submatches = submatches.join(","),
    )
}

/// Describes one match with offsets relative to its line.
fn submatch(haystack: &[u8], found: Range<usize>, line_start: usize) -> String {
    let start = found.start - line_start;
    let end = found.end - line_start;
    let text = text_or_bytes(&haystack[found]);
    format!("{{\"match\":{text},\"start\":{start},\"end\":{end}}}")
}

/// JSON strings are Unicode, so anything else is encoded as base64 under another key.
fn text_or_bytes(value: &[u8]) -> String {
    match str::from_utf8(value) {
        Ok(text) => format!("{{\"text\":{}}}", quoted(text)),
        Err(_) => format!("{{\"bytes\":\"{}\"}}", base64(value)),
    }
}

fn quoted(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\0'..='\x1f' => quoted.push_str(&format!("\\u{:04x}", u32::from(character))),
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const BYTES_PER_GROUP: usize = 3;
    const DIGITS_PER_GROUP: usize = 4;

    let mut encoded = String::with_capacity(bytes.len().div_ceil(BYTES_PER_GROUP) * DIGITS_PER_GROUP);
    for group in bytes.chunks(BYTES_PER_GROUP) {
        let byte = |index| u32::from(group.get(index).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for digit in 0..DIGITS_PER_GROUP {
            // A group of n bytes has n + 1 digits, the rest is padding.
            let is_padding = digit > group.len();
            let value = bits >> (18 - 6 * digit) & 0b11_1111;
            encoded.push(if is_padding { '=' } else { char::from(ALPHABET[value as usize]) });
        }
    }
    encoded
}
