//! Adds the lines around the selected ones.

use crate::lines::Line;
use crate::matches::Matches;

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

/// Reports the selected lines of a text together with their context, in order and each line at
/// most once. The text may come in several blocks.
#[derive(Debug)]
pub struct ContextVisitor {
    context: Context,
    /// Number of the last line reported, zero before the first one.
    last_reported: usize,
    /// How many lines of context after the last selected line are still to be reported.
    pending_after: usize,
}

type Report<'r> = &'r mut dyn FnMut(Event<'_>);

impl ContextVisitor {
    pub fn new(context: Context) -> Self {
        Self { context, last_reported: 0, pending_after: 0 }
    }

    pub fn is_context_pending(&self) -> bool {
        self.pending_after > 0
    }

    /// Reports the lines of the next block. Returns how many were selected.
    pub fn visit(&mut self, matches: &Matches<'_>, report: Report<'_>) -> usize {
        let haystack = matches.block.haystack;
        let mut next = matches.block.first_line();
        while next.as_ref().is_some_and(|line| line.number <= self.last_reported) {
            next = next.and_then(|line| line.next(haystack));
        }

        let mut selected_count = 0;
        for selected in matches.lines() {
            self.report_after(haystack, next, selected.range.start, report);
            self.report_before(haystack, &selected, report);
            self.report_line(&selected, LineKind::Selected, report);
            self.pending_after = self.context.after;
            next = selected.next(haystack);
            selected_count += 1;
        }
        self.report_after(haystack, next, haystack.len(), report);
        selected_count
    }

    /// Reports the pending context from `next` on, stopping before the line at `limit`.
    fn report_after(&mut self, haystack: &[u8], mut next: Option<Line>, limit: usize, report: Report<'_>) {
        while let Some(line) = next.filter(|line| self.pending_after > 0 && line.range.start < limit) {
            self.report_line(&line, LineKind::Context, report);
            self.pending_after -= 1;
            next = line.next(haystack);
        }
    }

    /// Reports the context before `selected` that has not been reported yet.
    fn report_before(&mut self, haystack: &[u8], selected: &Line, report: Report<'_>) {
        let mut first = selected.clone();
        for _ in 0..self.context.before {
            match first.previous(haystack) {
                Some(line) if line.number > self.last_reported => first = line,
                _ => break,
            }
        }
        if self.context.is_enabled() && self.last_reported > 0 && first.number > self.last_reported + 1 {
            report(Event::Gap);
        }
        while first.number < selected.number {
            self.report_line(&first, LineKind::Context, report);
            match first.next(haystack) {
                Some(line) => first = line,
                None => break,
            }
        }
    }

    fn report_line(&mut self, line: &Line, kind: LineKind, report: Report<'_>) {
        report(Event::Line(line, kind));
        self.last_reported = line.number;
    }
}
