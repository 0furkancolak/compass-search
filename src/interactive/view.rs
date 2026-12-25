//! Draws the screen.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color as ScreenColor, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::app::{App, Preview, Progress};
use super::fragment::{self, Fragment};
use super::live::MAX_HITS;
use crate::render::Color;

#[cfg(test)]
mod tests;

const PROMPT: &str = "> ";
const KEYS: &str = "Enter open  ↑↓ select  Ctrl-R search again  Esc quit";
/// Below this width, the preview goes under the list.
const MIN_WIDTH_SIDE_BY_SIDE: u16 = 100;
/// Longer paths are shortened in the list. The title of the preview shows them in full.
const MAX_PATH_WIDTH: usize = 30;

struct Theme {
    path: Style,
    number: Style,
    found: Style,
    error: Style,
}

impl Theme {
    fn new(color: Color) -> Self {
        let bold = Style::new().add_modifier(Modifier::BOLD);
        match color {
            Color::On => Self {
                path: Style::new().fg(ScreenColor::Magenta),
                number: Style::new().fg(ScreenColor::Green),
                found: bold.fg(ScreenColor::Red),
                error: Style::new().fg(ScreenColor::Red),
            },
            Color::Off => Self {
                path: Style::new(),
                number: Style::new(),
                found: bold.add_modifier(Modifier::UNDERLINED),
                error: bold,
            },
        }
    }
}

pub fn draw(frame: &mut Frame<'_>, app: &App, color: Color) {
    let theme = Theme::new(color);
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)]);
    let [query, middle, status] = rows.areas(frame.area());
    let halves = [Constraint::Percentage(50), Constraint::Percentage(50)];
    let is_wide = middle.width >= MIN_WIDTH_SIDE_BY_SIDE;
    let columns = if is_wide { Layout::horizontal(halves) } else { Layout::vertical(halves) };
    let [list, preview] = columns.areas(middle);

    draw_query(frame, app, query);
    draw_hits(frame, app, &theme, list);
    draw_preview(frame, app.preview(), &theme, preview);
    draw_status(frame, app, &theme, status);
}

fn draw_query(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let line = Line::from(vec![Span::raw(PROMPT), Span::raw(app.query())]);
    let before_cursor = PROMPT.len() + Span::raw(app.query_before_cursor()).width();
    let cursor = u16::try_from(before_cursor).unwrap_or(u16::MAX);
    // A long query is shifted so that the cursor stays visible.
    let hidden = (cursor + 1).saturating_sub(area.width);
    frame.render_widget(Paragraph::new(line).scroll((0, hidden)), area);
    frame.set_cursor_position((area.x + cursor - hidden, area.y));
}

fn draw_hits(frame: &mut Frame<'_>, app: &App, theme: &Theme, area: Rect) {
    let block = Block::bordered();
    let height = usize::from(block.inner(area).height);
    let first = first_visible(app.selected(), app.hits().len(), height);
    let lines: Vec<_> = app
        .hits()
        .iter()
        .enumerate()
        .skip(first)
        .take(height)
        .map(|(index, hit)| {
            let path = fragment::printable(hit.path.as_os_str().as_encoded_bytes());
            let mut spans = vec![
                Span::styled(shortened(&path), theme.path),
                Span::styled(format!(":{} ", hit.line_number), theme.number),
            ];
            spans.extend(styled(&hit.text, theme));
            selectable(Line::from(spans), index == app.selected())
        })
        .collect();
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

/// Keeps the selected line in the middle, except near both ends.
fn first_visible(selected: usize, count: usize, height: usize) -> usize {
    selected.saturating_sub(height / 2).min(count.saturating_sub(height))
}

/// Keeps the end of a path, which says more than the start.
fn shortened(path: &str) -> String {
    let width = path.chars().count();
    if width <= MAX_PATH_WIDTH {
        return path.to_owned();
    }
    let end: String = path.chars().skip(width - MAX_PATH_WIDTH + 1).collect();
    format!("…{end}")
}

fn selectable(line: Line<'_>, is_selected: bool) -> Line<'_> {
    if is_selected { line.style(Style::new().add_modifier(Modifier::REVERSED)) } else { line }
}

fn styled<'a>(fragments: &'a [Fragment], theme: &Theme) -> impl Iterator<Item = Span<'a>> {
    let found = theme.found;
    fragments.iter().map(move |fragment| {
        Span::styled(fragment.text.as_str(), if fragment.is_match { found } else { Style::new() })
    })
}

fn draw_preview(frame: &mut Frame<'_>, preview: Option<&Preview>, theme: &Theme, area: Rect) {
    let Some(preview) = preview else {
        frame.render_widget(Block::bordered(), area);
        return;
    };
    let block = Block::bordered().title(fragment::printable(preview.path.as_os_str().as_encoded_bytes()));
    let lines = match &preview.lines {
        Ok(lines) => preview_lines(preview, lines, theme, usize::from(block.inner(area).height)),
        Err(error) => vec![Line::styled(error.as_str(), theme.error)],
    };
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn preview_lines<'a>(
    preview: &Preview,
    lines: &'a [Vec<Fragment>],
    theme: &Theme,
    height: usize,
) -> Vec<Line<'a>> {
    let first = first_visible(preview.line_number - preview.first_number, lines.len(), height);
    let number_width = (preview.first_number + lines.len()).to_string().len();
    let numbered = (preview.first_number..).zip(lines).skip(first).take(height);
    numbered
        .map(|(number, text)| {
            let mut spans = vec![Span::styled(format!("{number:number_width$} "), theme.number)];
            spans.extend(styled(text, theme));
            selectable(Line::from(spans), number == preview.line_number)
        })
        .collect()
}

fn draw_status(frame: &mut Frame<'_>, app: &App, theme: &Theme, area: Rect) {
    let line = match app.message() {
        // A pattern error has several lines, and the last one says what is wrong.
        Some(message) => Line::styled(message.lines().last().unwrap_or_default(), theme.error),
        None => Line::raw(format!("{}{KEYS}", progress_text(app))),
    };
    frame.render_widget(line, area);
}

fn progress_text(app: &App) -> String {
    let position = if app.hits().is_empty() { 0 } else { app.selected() + 1 };
    let count = format!("{position}/{}", app.hits().len());
    match app.progress() {
        Progress::Idle => String::new(),
        Progress::Started | Progress::Running => format!("{count} searching...  "),
        Progress::Ended(end) => {
            let truncated =
                if end.is_truncated { format!(" (only {MAX_HITS} shown)") } else { String::new() };
            let skipped = match end.skipped_files {
                0 => String::new(),
                files => format!(", {files} not readable"),
            };
            format!("{count} lines{truncated}{skipped}  ")
        }
    }
}
