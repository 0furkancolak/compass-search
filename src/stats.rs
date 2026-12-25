//! Totals of a search, for `--stats`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::matches::Matches;

#[derive(Debug, Default)]
pub struct Stats {
    matches: AtomicU64,
    matched_lines: AtomicU64,
    files_with_matches: AtomicU64,
    files_searched: AtomicU64,
    bytes_searched: AtomicU64,
}

impl Stats {
    pub fn add_block(&self, matches: &Matches<'_>) {
        let mut line_count = 0;
        let mut match_count = 0;
        for line in matches.lines() {
            line_count += 1;
            match_count += matches.on_line(&line).len() as u64;
        }
        add(&self.matches, match_count);
        add(&self.matched_lines, line_count);
        add(&self.bytes_searched, (matches.block.haystack.len() - matches.block.searched) as u64);
    }

    pub fn add_file(&self, has_match: bool) {
        add(&self.files_with_matches, u64::from(has_match));
        add(&self.files_searched, 1);
    }

    pub fn summary(&self, elapsed: Duration) -> String {
        let total = |total: &AtomicU64| total.load(Ordering::Relaxed);
        format!(
            "\n{} matches\n{} matched lines\n{} files contained matches\n{} files searched\n\
             {} bytes searched\n{:.6} seconds total\n",
            total(&self.matches),
            total(&self.matched_lines),
            total(&self.files_with_matches),
            total(&self.files_searched),
            total(&self.bytes_searched),
            elapsed.as_secs_f64(),
        )
    }
}

fn add(total: &AtomicU64, count: u64) {
    total.fetch_add(count, Ordering::Relaxed);
}
