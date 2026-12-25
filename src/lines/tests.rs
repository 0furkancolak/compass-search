use super::*;
use crate::pattern::{Options, compile};

fn matching_lines(pattern: &str, haystack: &str) -> Vec<(usize, String)> {
    let regex = compile(&[pattern.to_owned()], Options::default()).unwrap();
    MatchingLines::starting_at(&regex, haystack.as_bytes(), Line::starting_at(haystack.as_bytes(), 0, 1))
        .map(|line| (line.number, haystack[line.range].to_owned()))
        .collect()
}

fn owned(lines: &[(usize, &str)]) -> Vec<(usize, String)> {
    lines.iter().map(|(number, text)| (*number, (*text).to_owned())).collect()
}

#[test]
fn reports_each_line_once_with_its_number() {
    assert_eq!(matching_lines("a", "aaa\nb\n\nba"), owned(&[(1, "aaa"), (4, "ba")]));
}

#[test]
fn empty_matches_count_real_lines_only() {
    assert_eq!(matching_lines("", "x\n\ny\n"), owned(&[(1, "x"), (2, ""), (3, "y")]));
    assert_eq!(matching_lines("^$", "x\n\ny\n"), owned(&[(2, "")]));
    assert_eq!(matching_lines("", ""), []);
}

#[test]
fn searching_whole_buffer_equals_searching_line_by_line() {
    let haystack = "fn main() {\n\n  let a = 1;\r\n\tb\n}\nend a";
    for pattern in [r"\s", r"\s+$", "^", "$", r"[^a]+", r"\ba\b", r"\A\s", r"a?", r"(?s).*b", "^$"] {
        let regex = compile(&[pattern.to_owned()], Options::default()).unwrap();
        let expected: Vec<_> = haystack
            .split('\n')
            .enumerate()
            .filter(|(_, line)| regex.is_match(line))
            .map(|(index, line)| (index + 1, line.to_owned()))
            .collect();
        assert_eq!(matching_lines(pattern, haystack), expected, "{pattern}");
    }
}

#[test]
fn walks_to_neighbouring_lines() {
    let haystack = b"one\n\nthree";
    let first = Line::starting_at(haystack, 0, 1).unwrap();
    let second = first.next(haystack).unwrap();
    let third = second.next(haystack).unwrap();

    assert_eq!(second, Line { number: 2, range: 4..4 });
    assert_eq!(third, Line { number: 3, range: 5..10 });
    assert_eq!(third.next(haystack), None);
    assert_eq!(third.previous(haystack), Some(second));
    assert_eq!(first.previous(haystack), None);
}
