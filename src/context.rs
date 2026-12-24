//! Adds the lines around the selected ones.

use crate::lines::Line;
use crate::matches::FileMatches;

/// Number of lines to show around each selected line.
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
pub enum LineKind {
    Selected,
    Context,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event<'l> {
    Line(&'l Line, LineKind),
    /// Lines were left out between two groups.
    Gap,
}

/// Reports the selected lines together with their context, in order and each line at most once.
/// Returns whether any line was selected.
pub fn visit(matches: &FileMatches<'_>, context: Context, report: &mut dyn FnMut(Event<'_>)) -> bool {
    let haystack = matches.haystack;
    let mut last_reported: Option<Line> = None;
    for selected in matches.lines() {
        if let Some(last) = last_reported.take() {
            last_reported = Some(lines_after(haystack, last, selected.range.start, context, report));
        }
        lines_before(haystack, &selected, last_reported.as_ref(), context, report);
        report(Event::Line(&selected, LineKind::Selected));
        last_reported = Some(selected);
    }
    let Some(last) = last_reported else {
        return false;
    };
    lines_after(haystack, last, haystack.len(), context, report);
    true
}

/// Reports the context after `last`, stopping before the line at `limit`. Returns the last line reported.
fn lines_after(
    haystack: &[u8],
    mut last: Line,
    limit: usize,
    context: Context,
    report: &mut dyn FnMut(Event<'_>),
) -> Line {
    for _ in 0..context.after {
        match last.next(haystack) {
            Some(line) if line.range.start < limit => {
                report(Event::Line(&line, LineKind::Context));
                last = line;
            }
            _ => break,
        }
    }
    last
}

/// Reports the context before `selected` that has not been reported yet.
fn lines_before(
    haystack: &[u8],
    selected: &Line,
    last_reported: Option<&Line>,
    context: Context,
    report: &mut dyn FnMut(Event<'_>),
) {
    let first_unreported = last_reported.map_or(1, |line| line.number + 1);
    let mut first = selected.clone();
    for _ in 0..context.before {
        match first.previous(haystack) {
            Some(line) if line.number >= first_unreported => first = line,
            _ => break,
        }
    }
    if context.is_enabled() && last_reported.is_some() && first.number > first_unreported {
        report(Event::Gap);
    }
    while first.number < selected.number {
        report(Event::Line(&first, LineKind::Context));
        match first.next(haystack) {
            Some(line) => first = line,
            None => break,
        }
    }
}
