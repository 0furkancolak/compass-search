//! What the screen shows and how keys change it.

use std::path::PathBuf;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::fragment::Fragment;
use super::live::Content;
use crate::cli::Order;

#[cfg(test)]
mod tests;

const PAGE: usize = 20;

/// A line that matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub path: PathBuf,
    pub line_number: usize,
    pub text: Vec<Fragment>,
}

#[derive(Debug, Default)]
pub struct SearchEnd {
    pub skipped_files: usize,
    pub is_truncated: bool,
    pub failure: Option<String>,
}

/// The part of a file around a hit.
#[derive(Debug)]
pub struct Preview {
    pub path: PathBuf,
    pub line_number: usize,
    /// Number of the first of `lines`.
    pub first_number: usize,
    pub lines: Result<Vec<Vec<Fragment>>, String>,
}

/// What the caller has to do after a key.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    None,
    /// The query changed or its results are to be renewed.
    Search,
    Open(Hit),
    Quit,
}

#[derive(Debug)]
pub enum Progress {
    Idle,
    /// The hits on the screen still belong to the previous query.
    Started,
    Running,
    Ended(SearchEnd),
}

pub struct App {
    query: String,
    /// Where typed text goes, as a byte position in the query.
    cursor: usize,
    order: Order,
    hits: Vec<Hit>,
    selected: usize,
    /// Whether the user chose the selected hit. Otherwise it is just the first one.
    has_moved: bool,
    preview: Option<Preview>,
    progress: Progress,
    message: Option<String>,
}

impl App {
    pub fn new(query: &str, order: Order) -> Self {
        Self {
            query: query.to_owned(),
            cursor: query.len(),
            order,
            hits: Vec::new(),
            selected: 0,
            has_moved: false,
            preview: None,
            progress: Progress::Idle,
            message: None,
        }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn query_before_cursor(&self) -> &str {
        &self.query[..self.cursor]
    }

    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn selected_hit(&self) -> Option<&Hit> {
        self.hits.get(self.selected)
    }

    pub fn preview(&self) -> Option<&Preview> {
        self.preview.as_ref()
    }

    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    /// Something that went wrong, for example with the pattern.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    pub fn set_message(&mut self, message: Option<String>) {
        self.message = message;
    }

    pub fn press(&mut self, key: KeyEvent) -> Action {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return match key.code {
                KeyCode::Char('c') => Action::Quit,
                KeyCode::Char('r') => Action::Search,
                KeyCode::Char('u') => self.delete_from(0),
                KeyCode::Char('w') => self.delete_from(self.word_start()),
                KeyCode::Char('n') => self.select(self.selected + 1),
                KeyCode::Char('p') => self.select(self.selected.saturating_sub(1)),
                _ => Action::None,
            };
        }
        match key.code {
            KeyCode::Esc => Action::Quit,
            KeyCode::Enter => self.selected_hit().cloned().map_or(Action::None, Action::Open),
            KeyCode::Down => self.select(self.selected + 1),
            KeyCode::Up => self.select(self.selected.saturating_sub(1)),
            KeyCode::PageDown => self.select(self.selected + PAGE),
            KeyCode::PageUp => self.select(self.selected.saturating_sub(PAGE)),
            KeyCode::Left => self.move_cursor(self.previous_character()),
            KeyCode::Right => self.move_cursor(self.next_character()),
            KeyCode::Home => self.move_cursor(0),
            KeyCode::End => self.move_cursor(self.query.len()),
            KeyCode::Backspace => self.delete_from(self.previous_character()),
            KeyCode::Char(character) => self.insert(&character.to_string()),
            _ => Action::None,
        }
    }

    /// A pattern is a single line, so only the first line is used.
    pub fn paste(&mut self, text: &str) -> Action {
        // Terminals send line breaks in pasted text as carriage returns.
        self.insert(text.split(['\r', '\n']).next().unwrap_or_default())
    }

    fn insert(&mut self, text: &str) -> Action {
        let text: String = text.chars().filter(|character| !character.is_control()).collect();
        if text.is_empty() {
            return Action::None;
        }
        self.query.insert_str(self.cursor, &text);
        self.cursor += text.len();
        Action::Search
    }

    /// Deletes the text between `start` and the cursor.
    fn delete_from(&mut self, start: usize) -> Action {
        if start == self.cursor {
            return Action::None;
        }
        self.query.replace_range(start..self.cursor, "");
        self.cursor = start;
        Action::Search
    }

    fn move_cursor(&mut self, position: usize) -> Action {
        self.cursor = position;
        Action::None
    }

    fn previous_character(&self) -> usize {
        self.query_before_cursor().char_indices().next_back().map_or(0, |(position, _)| position)
    }

    fn next_character(&self) -> usize {
        let character = self.query[self.cursor..].chars().next();
        self.cursor + character.map_or(0, char::len_utf8)
    }

    fn word_start(&self) -> usize {
        let before = self.query_before_cursor().trim_end();
        let space = before.char_indices().rfind(|(_, character)| character.is_whitespace());
        space.map_or(0, |(position, character)| position + character.len_utf8())
    }

    fn select(&mut self, index: usize) -> Action {
        self.selected = index.min(self.hits.len().saturating_sub(1));
        self.has_moved = true;
        Action::None
    }

    /// The old hits stay until there are new ones, so that the screen does not flicker.
    pub fn begin_search(&mut self) {
        self.progress = Progress::Started;
        self.message = None;
    }

    pub fn clear_results(&mut self, message: Option<String>) {
        self.remove_hits();
        self.progress = Progress::Idle;
        self.message = message;
    }

    fn remove_hits(&mut self) {
        self.hits.clear();
        self.selected = 0;
        self.has_moved = false;
        self.preview = None;
    }

    pub fn update(&mut self, content: Content) {
        if matches!((&self.progress, &content), (Progress::Started, Content::Hits(_) | Content::SearchEnd(_)))
        {
            self.remove_hits();
            self.progress = Progress::Running;
        }
        match content {
            Content::Hits(hits) => self.add_hits(hits),
            Content::SearchEnd(end) => {
                self.message.clone_from(&end.failure);
                self.progress = Progress::Ended(end);
            }
            Content::Preview(preview) => self.preview = Some(preview),
        }
    }

    /// Files arrive in any order. Unless another order is wanted, they are sorted by path.
    fn add_hits(&mut self, hits: Vec<Hit>) {
        if self.order != Order::None {
            self.hits.extend(hits);
            return;
        }
        let Some(first) = hits.first() else {
            return;
        };
        let position = self.hits.partition_point(|hit| hit.path <= first.path);
        if self.has_moved && position <= self.selected {
            self.selected += hits.len();
        }
        self.hits.splice(position..position, hits);
    }
}
