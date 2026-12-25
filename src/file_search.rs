//! Searches one text and formats what is found.

use std::path::Path;

use crate::context::{ContextVisitor, HeadingContext};
use crate::hyperlink::Hyperlink;
use crate::json;
use crate::matches::{Block, Matcher};
use crate::render::{Color, Renderer, Style};
use crate::stats::Stats;

#[cfg(test)]
mod tests;

/// What to print about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Lines,
    Count,
    FileNames,
    FileNamesWithoutMatch,
    /// The files are not even opened.
    AllFileNames,
    Json,
}

/// What to print and how. The same for all files.
#[derive(Clone, Copy, Debug)]
pub struct Format<'a> {
    pub mode: Mode,
    pub style: Style,
    pub links: bool,
    pub headings: HeadingContext,
    /// Where to add the totals, if they are wanted.
    pub stats: Option<&'a Stats>,
}

/// A search of one text, which comes as a whole or in blocks.
pub struct FileSearch<'a> {
    matcher: &'a Matcher,
    format: Format<'a>,
    path: &'a Path,
    link: Option<Hyperlink>,
    context: ContextVisitor,
    selected_count: usize,
}

impl<'a> FileSearch<'a> {
    pub fn new(matcher: &'a Matcher, format: Format<'a>, path: &'a Path) -> Self {
        let wants_link = format.links && format.style.color == Color::On;
        Self {
            matcher,
            format,
            path,
            link: if wants_link { Hyperlink::to_file(path) } else { None },
            context: ContextVisitor::new(format.style.context, format.headings),
            selected_count: 0,
        }
    }

    /// Searches the next block and appends the output about it.
    pub fn add_block(&mut self, block: Block<'_>, output: &mut Vec<u8>) {
        let matches = self.matcher.search(block, self.selected_count);
        if let Some(stats) = self.format.stats {
            stats.add_block(&matches);
        }
        let is_first = self.selected_count == 0;
        self.selected_count += match self.format.mode {
            Mode::Lines => {
                let mut renderer = Renderer {
                    style: self.format.style,
                    matches: &matches,
                    path: self.path,
                    link: self.link.as_ref(),
                    output,
                };
                renderer.lines(&mut self.context)
            }
            Mode::Json => json::write_block(&matches, &mut self.context, self.path, is_first, output),
            Mode::Count => matches.lines().count(),
            Mode::FileNames | Mode::FileNamesWithoutMatch => matches.lines().take(1).count(),
            Mode::AllFileNames => 0,
        };
    }

    /// Whether more text cannot change the output.
    pub fn is_finished(&self) -> bool {
        match self.format.mode {
            Mode::AllFileNames => true,
            Mode::FileNames | Mode::FileNamesWithoutMatch if self.selected_count > 0 => true,
            _ => {
                let limit = self.matcher.line_limit;
                limit.is_some_and(|limit| self.selected_count >= limit) && !self.context.is_context_pending()
            }
        }
    }

    /// Appends the output that is known only at the end. Returns whether the search was successful,
    /// which is not the same as having output: an empty match has no matching part to print.
    pub fn finish(self, output: &mut Vec<u8>) -> bool {
        let has_match = self.selected_count > 0;
        if let Some(stats) = self.format.stats {
            stats.add_file(has_match);
        }
        let is_successful = match self.format.mode {
            Mode::AllFileNames => true,
            Mode::FileNamesWithoutMatch => !has_match,
            _ => has_match,
        };
        if is_successful {
            let link = self.link.as_ref();
            match self.format.mode {
                Mode::Lines => {}
                Mode::Json => json::write_end(self.path, output),
                Mode::Count => {
                    self.format.style.path(self.path, link, output);
                    output.extend_from_slice(format!(":{}\n", self.selected_count).as_bytes());
                }
                Mode::FileNames | Mode::FileNamesWithoutMatch | Mode::AllFileNames => {
                    self.format.style.path(self.path, link, output);
                    output.push(b'\n');
                }
            }
        }
        is_successful
    }
}
