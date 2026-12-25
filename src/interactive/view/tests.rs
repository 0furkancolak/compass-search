use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::*;
use crate::cli::Order;
use crate::interactive::app::{Hit, SearchEnd};
use crate::interactive::live::Content;

fn screen(app: &App, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw(frame, app, Color::On)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..height).map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect()).collect()
}

fn text(text: &str) -> Vec<Fragment> {
    vec![Fragment { text: text.to_owned(), is_match: false }]
}

fn app_with_hits(count: usize) -> App {
    let mut app = App::new("query", Order::None);
    let path = "some/very/long/path/to/a/directory/with/file.rs";
    let hits = (1..=count).map(|number| Hit { path: path.into(), line_number: number, text: text("found") });
    app.update(Content::Hits(hits.collect()));
    app.update(Content::SearchEnd(SearchEnd { skipped_files: 2, is_truncated: true, failure: None }));
    app
}

fn preview(lines: Result<Vec<Vec<Fragment>>, String>) -> Content {
    Content::Preview(Preview { path: "a.rs".into(), line_number: 9, first_number: 8, lines })
}

#[test]
fn shows_the_query_the_hits_the_preview_and_the_state() {
    let mut app = app_with_hits(3);
    app.update(preview(Ok(vec![text("eight"), text("nine"), text("ten")])));
    let rows = screen(&app, 120, 8);
    assert!(rows[0].starts_with("> query"));
    assert!(rows[1].contains("a.rs"));
    assert!(rows[2].contains("ry/with/file.rs:1 found"), "{}", rows[2]);
    assert!(rows[2].contains(" 8 eight"));
    assert!(rows[3].contains(" 9 nine"));
    assert!(rows[7].starts_with("1/3 lines (only 10000 shown), 2 not readable  Enter open"), "{}", rows[7]);
}

#[test]
fn a_narrow_screen_shows_the_preview_below() {
    let mut app = app_with_hits(1);
    app.update(preview(Err("binary data".to_owned())));
    let rows = screen(&app, 60, 10);
    assert!(rows[2].contains("found"));
    assert!(rows[6].contains("binary data"));
}

#[test]
fn the_selected_hit_is_always_visible() {
    let mut app = app_with_hits(100);
    for _ in 0..50 {
        app.press(KeyEvent::from(KeyCode::Down));
    }
    assert!(screen(&app, 120, 10).iter().any(|row| row.contains("file.rs:51 found")));
    for _ in 0..3 {
        app.press(KeyEvent::from(KeyCode::PageDown));
    }
    assert!(screen(&app, 120, 10)[7].contains("file.rs:100 found"));
}

#[test]
fn tiny_screens_and_long_queries_do_not_panic() {
    let mut app = app_with_hits(3);
    app.paste(&"long ".repeat(100));
    app.update(preview(Ok(Vec::new())));
    for width in 1..12 {
        for height in 1..8 {
            screen(&app, width, height);
        }
    }
    assert!(screen(&app, 20, 5)[0].contains("long"));
}

#[test]
fn a_pattern_error_is_shown_instead_of_the_state() {
    let mut app = app_with_hits(3);
    app.clear_results(Some("invalid pattern: regex parse error:\n  (\nerror: unclosed group".to_owned()));
    assert!(screen(&app, 80, 5)[4].starts_with("error: unclosed group"));
}
