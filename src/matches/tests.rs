use super::*;
use crate::pattern::{self, Options};

fn matcher(pattern: &str, reach: Reach, selection: Selection) -> Matcher {
    let regex = pattern::compile(&[pattern.to_owned()], Options { reach, ..Options::default() }).unwrap();
    Matcher { regex, reach, selection, line_limit: None, replacement: None }
}

fn numbers(matcher: &Matcher, haystack: &str) -> Vec<usize> {
    matcher.search(Block::whole(haystack.as_bytes()), 0).lines().map(|line| line.number).collect()
}

#[test]
fn selections_complement_each_other() {
    let haystack = "a\n\nb\na";
    for pattern in ["a", "", "^$", "z", "b"] {
        let matching = numbers(&matcher(pattern, Reach::SingleLine, Selection::Matching), haystack);
        let others = numbers(&matcher(pattern, Reach::SingleLine, Selection::NotMatching), haystack);
        let mut all = [matching, others].concat();
        all.sort();
        assert_eq!(all, [1, 2, 3, 4], "{pattern}");
    }
}

#[test]
fn line_limit_applies_to_the_selected_lines() {
    let limited = Matcher { line_limit: Some(2), ..matcher("a", Reach::SingleLine, Selection::NotMatching) };
    assert_eq!(numbers(&limited, "a\nb\nc\nd"), [2, 3]);
}

#[test]
fn spanning_matches_touch_each_line_once() {
    let multi_line = |pattern| matcher(pattern, Reach::MultiLine, Selection::Matching);
    // The first match ends on the line on which the second one starts.
    assert_eq!(numbers(&multi_line(r"\w\n\w"), "ab\ncd\nef\n\ngh\n"), [1, 2, 3]);
    assert_eq!(numbers(&multi_line(r"b\n"), "ab\ncd\n"), [1]);
    assert_eq!(numbers(&multi_line("^"), "a\n\nb\n"), [1, 2, 3]);
    assert_eq!(numbers(&multi_line("$"), "a\nb"), [1, 2]);
}

#[test]
fn multi_line_search_agrees_with_single_line_search_on_simple_patterns() {
    let haystack = "one two\n\nthree one\r\none";
    for pattern in ["one", "o|t", "^", "$", "^$", r"\bone$", "x*"] {
        assert_eq!(
            numbers(&matcher(pattern, Reach::MultiLine, Selection::Matching), haystack),
            numbers(&matcher(pattern, Reach::SingleLine, Selection::Matching), haystack),
            "{pattern}"
        );
    }
}

#[test]
fn a_spanning_match_is_cut_at_the_line_borders() {
    let matcher = matcher(r"b\ncd\ne", Reach::MultiLine, Selection::Matching);
    let matches = matcher.search(Block::whole(b"ab\ncd\nef"), 0);
    let parts: Vec<_> = matches.lines().flat_map(|line| matches.on_line(&line)).collect();
    assert_eq!(parts, [1..2, 3..5, 6..7]);
}
