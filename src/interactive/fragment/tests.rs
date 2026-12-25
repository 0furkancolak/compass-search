use std::slice::from_ref;

use super::*;

fn marked(fragments: Vec<Fragment>) -> String {
    let mark = |fragment: Fragment| match fragment.is_match {
        true => format!("[{}]", fragment.text),
        false => fragment.text,
    };
    fragments.into_iter().map(mark).collect()
}

#[test]
fn matches_are_marked_and_control_characters_replaced() {
    assert_eq!(marked(whole_line(b"\ta\x1b[2Jb a\r", &[1..2, 7..8])), "    [a]\u{fffd}[2Jb[ ]a");
    assert_eq!(marked(whole_line(b"ab", &[0..0, 1..2])), "a[b]");
}

#[test]
fn an_excerpt_leaves_out_the_indentation_and_starts_near_the_match() {
    assert_eq!(marked(excerpt(b"\t\tlet x", from_ref(&(6..7)))), "let [x]");
    let line = format!("{}x{}", "é".repeat(500), "z".repeat(1000));
    let found = marked(excerpt(line.as_bytes(), from_ref(&(1000..1001))));
    assert!(found.starts_with(&format!("{}[x]z", "é".repeat(10))), "{found}");
    assert!(found.len() < 500);
}

#[test]
fn a_match_outside_the_visible_part_is_left_out() {
    let line = vec![b'a'; 1000];
    assert_eq!(marked(whole_line(&line, &[399..500, 600..700])), format!("{}[a]", "a".repeat(399)));
}
