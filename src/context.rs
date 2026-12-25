//! Adds the lines around the selected ones.

use crate::headings::Headings;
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
    /// Contains the selected line according to the indentation.
    Heading,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event<'l> {
    Line(&'l Line, LineKind),
    /// Lines were left out between two groups.
    Gap,
}

/// Whether to report the lines that contain a selected one, such as the start of its function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadingContext {
    Shown,
    Hidden,
}

/// Reports the selected lines of a text together with their context, in order and each line at
/// most once. The text may come in several blocks, unless headings are wanted.
pub struct ContextVisitor {
    context: Context,
    /// Number of the last line reported, zero before the first one.
    last_reported: usize,
    /// How many lines of context after the last selected line are still to be reported.
    pending_after: usize,
    headings: HeadingContext,
    open_headings: Headings,
}

type Report<'r> = &'r mut dyn FnMut(Event<'_>);

impl ContextVisitor {
    pub fn new(context: Context, headings: HeadingContext) -> Self {
        Self { context, last_reported: 0, pending_after: 0, headings, open_headings: Headings::default() }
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

        self.open_headings = Headings::new(matches.block.first_line());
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
        let headings = self.unreported_headings(haystack, selected, first.number);
        let first_number = headings.first().map_or(first.number, |heading| heading.number);
        if self.context.is_enabled() && self.last_reported > 0 && first_number > self.last_reported + 1 {
            report(Event::Gap);
        }
        for heading in &headings {
            self.report_line(heading, LineKind::Heading, report);
        }
        while first.number < selected.number {
            self.report_line(&first, LineKind::Context, report);
            match first.next(haystack) {
                Some(line) => first = line,
                None => break,
            }
        }
    }

    /// The headings of `selected` that come before the line `limit` and have not been reported.
    fn unreported_headings(&mut self, haystack: &[u8], selected: &Line, limit: usize) -> Vec<Line> {
        if self.headings == HeadingContext::Hidden {
            return Vec::new();
        }
        let is_new = |line: &&Line| line.number > self.last_reported && line.number < limit;
        self.open_headings.around(haystack, selected).filter(is_new).cloned().collect()
    }

    fn report_line(&mut self, line: &Line, kind: LineKind, report: Report<'_>) {
        report(Event::Line(line, kind));
        self.last_reported = line.number;
    }
}
