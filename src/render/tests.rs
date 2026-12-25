use super::*;
use crate::context::HeadingContext;
use crate::matches::{Block, Matcher, Selection};
use crate::pattern::{Options, Reach, compile};

const PLAIN: Style = Style {
    color: Color::Off,
    context: Context { before: 0, after: 0 },
    part: Part::WholeLine,
    line_limit: None,
    line_numbers: LineNumbers::Shown,
    column: Column::Hidden,
};

fn render(pattern: &str, haystack: &[u8], style: Style) -> String {
    let regex = compile(&[pattern.to_owned()], Options::default()).unwrap();
    let matcher = Matcher {
        regex,
        reach: Reach::SingleLine,
        selection: Selection::Matching,
        line_limit: None,
        replacement: None,
    };
    let mut output = Vec::new();
    Renderer {
        style,
        matches: &matcher.search(Block::whole(haystack), 0),
        path: Path::new("f"),
        link: None,
        output: &mut output,
    }
    .lines(&mut ContextVisitor::new(style.context, HeadingContext::Hidden));
    String::from_utf8(output).unwrap()
}

fn with_context(before: usize, after: usize) -> Style {
    Style { context: Context { before, after }, ..PLAIN }
}

#[test]
fn prints_path_number_and_line() {
    assert_eq!(render("b", b"a\nb\nab", PLAIN), "f:2:b\nf:3:ab\n");
}

#[test]
fn separates_groups_that_do_not_touch() {
    let haystack = b"x\n2\n3\n4\n5\nx\n7\n";
    assert_eq!(render("x", haystack, with_context(1, 1)), "f:1:x\nf-2-2\n--\nf-5-5\nf:6:x\nf-7-7\n");
}

#[test]
fn joins_groups_that_touch_or_overlap() {
    let haystack = b"x\n2\n3\nx\nx\n";
    let joined = "f:1:x\nf-2-2\nf-3-3\nf:4:x\nf:5:x\n";
    assert_eq!(render("x", haystack, with_context(1, 1)), joined);
    assert_eq!(render("x", haystack, with_context(5, 5)), joined);
}

#[test]
fn huge_context_is_bounded_by_the_file() {
    let all = with_context(usize::MAX, usize::MAX);
    assert_eq!(render("x", b"1\nx\n3", all), "f-1-1\nf:2:x\nf-3-3\n");
}

#[test]
fn highlights_every_match_but_not_empty_ones() {
    let style = Style { color: Color::On, ..PLAIN };
    let prefix = "\x1b[35mf\x1b[0m:\x1b[32m1\x1b[0m:";
    assert_eq!(render("a", b"aba", style), format!("{prefix}\x1b[1;31ma\x1b[0mb\x1b[1;31ma\x1b[0m\n"));
    assert_eq!(render("z*", b"ab", style), format!("{prefix}ab\n"));
}

#[test]
fn shortens_a_long_line_around_its_first_match() {
    let haystack = format!("{}needle{}", "a".repeat(100), "b".repeat(100));
    let style = Style { line_limit: Some(20), ..PLAIN };
    assert_eq!(
        render("needle", haystack.as_bytes(), style),
        "f:1:[95 bytes omitted] aaaaaneedlebbbbbbbbb [91 bytes omitted]\n"
    );
}

#[test]
fn never_cuts_a_character_in_half() {
    let haystack = "ş".repeat(50);
    for limit in 1..20 {
        let style = Style { line_limit: Some(limit), ..PLAIN };
        // `render` fails on invalid UTF-8.
        assert!(render("ş", haystack.as_bytes(), style).contains("bytes omitted"));
    }
}
