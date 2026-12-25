use super::*;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn control(character: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL)
}

fn hit(path: &str, line_number: usize) -> Hit {
    Hit { path: path.into(), line_number, text: Vec::new() }
}

fn app_with_hits(files: &[&str]) -> App {
    let mut app = App::new("x", Order::None);
    app.begin_search();
    for path in files {
        app.update(Content::Hits(vec![hit(path, 1), hit(path, 2)]));
    }
    app
}

fn positions(app: &App) -> Vec<String> {
    app.hits().iter().map(|hit| format!("{}:{}", hit.path.display(), hit.line_number)).collect()
}

#[test]
fn typing_edits_the_query_at_the_cursor() {
    let mut app = App::new("", Order::None);
    for character in "aéc".chars() {
        assert_eq!(app.press(key(KeyCode::Char(character))), Action::Search);
    }
    app.press(key(KeyCode::Left));
    app.press(key(KeyCode::Left));
    app.press(key(KeyCode::Char('b')));
    assert_eq!((app.query(), app.query_before_cursor()), ("abéc", "ab"));
    app.press(key(KeyCode::Right));
    app.press(key(KeyCode::Backspace));
    assert_eq!(app.query(), "abc");
    app.press(key(KeyCode::Home));
    assert_eq!(app.press(key(KeyCode::Backspace)), Action::None);
    app.press(key(KeyCode::End));
    assert_eq!(app.press(control('u')), Action::Search);
    assert_eq!(app.query(), "");
}

#[test]
fn a_word_is_deleted_together_with_the_space_after_it() {
    let mut app = App::new("one two  ", Order::None);
    app.press(control('w'));
    assert_eq!(app.query(), "one ");
    app.press(control('w'));
    assert_eq!(app.query(), "");
}

#[test]
fn only_the_first_line_is_pasted() {
    let mut app = App::new("a", Order::None);
    assert_eq!(app.paste("b\x1bc\rrm\n"), Action::Search);
    assert_eq!(app.query(), "abc");
    assert_eq!(app.paste("\nx"), Action::None);
}

#[test]
fn hits_are_sorted_and_the_chosen_one_stays_selected() {
    let mut app = app_with_hits(&["c", "a"]);
    assert_eq!(positions(&app), ["a:1", "a:2", "c:1", "c:2"]);
    assert_eq!(app.selected(), 0);

    app.press(key(KeyCode::Down));
    app.press(key(KeyCode::Down));
    app.update(Content::Hits(vec![hit("b", 9)]));
    app.update(Content::Hits(vec![hit("d", 9)]));
    assert_eq!(app.press(key(KeyCode::Enter)), Action::Open(hit("c", 1)));
}

#[test]
fn a_wanted_order_is_kept() {
    let mut app = App::new("x", Order::Descending(crate::cli::SortKey::Path));
    app.update(Content::Hits(vec![hit("b", 1)]));
    app.update(Content::Hits(vec![hit("a", 1)]));
    assert_eq!(positions(&app), ["b:1", "a:1"]);
}

#[test]
fn the_selection_stays_within_the_list() {
    let mut app = app_with_hits(&["a"]);
    app.press(key(KeyCode::PageDown));
    assert_eq!(app.selected(), 1);
    app.press(key(KeyCode::PageUp));
    app.press(key(KeyCode::Up));
    assert_eq!(app.selected(), 0);

    let mut empty = app_with_hits(&[]);
    assert_eq!(empty.press(key(KeyCode::Down)), Action::None);
    assert_eq!(empty.press(key(KeyCode::Enter)), Action::None);
}

#[test]
fn old_hits_stay_until_the_new_search_has_news() {
    let mut app = app_with_hits(&["a"]);
    app.begin_search();
    assert_eq!(app.hits().len(), 2);
    app.update(Content::SearchEnd(SearchEnd::default()));
    assert!(app.hits().is_empty());

    let mut app = app_with_hits(&["a"]);
    app.clear_results(Some("wrong".to_owned()));
    assert_eq!((app.hits().len(), app.message()), (0, Some("wrong")));
}
