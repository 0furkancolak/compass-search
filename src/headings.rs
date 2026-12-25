//! Finds the lines that contain others according to the indentation, such as the start of the
//! function around a line.

use crate::lines::Line;

#[cfg(test)]
mod tests;

const TAB_WIDTH: usize = 8;

/// Lines starting like this continue or close something, or say nothing about what follows.
const NO_HEADING: [&[u8]; 11] = [b"{", b"}", b"(", b")", b"[", b"]", b"#", b"@", b"//", b"/*", b"</"];

struct Heading {
    line: Line,
    indentation: usize,
}

/// Goes through a text once, from top to bottom.
#[derive(Default)]
pub struct Headings {
    /// The headings around the current position, each indented more than the one before.
    open: Vec<Heading>,
    next: Option<Line>,
}

impl Headings {
    pub fn new(first_line: Option<Line>) -> Self {
        Self { open: Vec::new(), next: first_line }
    }

    /// The lines around `line`, outermost first. Must be called with later and later lines.
    pub fn around(&mut self, haystack: &[u8], line: &Line) -> impl Iterator<Item = &Line> {
        while let Some(passed) = self.next.take_if(|next| next.number < line.number) {
            self.next = passed.next(haystack);
            self.pass(haystack, passed);
        }
        let indentation = indentation(&haystack[line.range.clone()]).unwrap_or(0);
        self.open
            .iter()
            .take_while(move |heading| heading.indentation < indentation)
            .map(|heading| &heading.line)
    }

    fn pass(&mut self, haystack: &[u8], line: Line) {
        let text = &haystack[line.range.clone()];
        let Some(indentation) = indentation(text) else {
            return;
        };
        let start = text.trim_ascii_start();
        if NO_HEADING.iter().any(|prefix| start.starts_with(prefix)) {
            return;
        }
        while self.open.last().is_some_and(|heading| heading.indentation >= indentation) {
            self.open.pop();
        }
        self.open.push(Heading { line, indentation });
    }
}

/// Width of the space before the text, or `None` for a blank line.
fn indentation(text: &[u8]) -> Option<usize> {
    let mut width = 0;
    for byte in text {
        match byte {
            b' ' => width += 1,
            b'\t' => width = (width / TAB_WIDTH + 1) * TAB_WIDTH,
            b'\r' => return None,
            _ => return Some(width),
        }
    }
    None
}
