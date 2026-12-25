use super::*;

/// The text of the lines around the line that contains `wanted`.
fn around<'a>(text: &'a str, wanted: &str) -> Vec<&'a str> {
    let haystack = text.as_bytes();
    let first = Line::starting_at(haystack, 0, 1);
    let mut line = first.clone().unwrap();
    while !text[line.range.clone()].contains(wanted) {
        line = line.next(haystack).unwrap();
    }
    Headings::new(first).around(haystack, &line).map(|heading| text[heading.range.clone()].trim()).collect()
}

#[test]
fn less_indented_lines_above_are_headings() {
    let text =
        "impl A {\n    fn one() {\n        1\n    }\n\n    fn two() {\n        if x {\n            y\n";
    assert_eq!(around(text, "y"), ["impl A {", "fn two() {", "if x {"]);
    assert_eq!(around(text, "fn two"), ["impl A {"]);
    assert!(around(text, "impl").is_empty());
}

#[test]
fn a_signature_may_take_several_lines() {
    assert_eq!(around("int f(\n\tint a)\n{\n\treturn x;\n}\n", "x"), ["int f("]);
    assert_eq!(around("fn f(\n    a: u8,\n) -> u8 {\n    x\n}\n", "x"), ["fn f("]);
}

#[test]
fn comments_blank_lines_and_directives_are_no_headings() {
    assert_eq!(around("def f():\n# note\n\n  \r\n#if A\n    x\n", "x"), ["def f():"]);
}

#[test]
fn a_tab_reaches_the_next_multiple_of_eight() {
    assert_eq!(around("a\n    b\n\tx\n", "x"), ["a", "b"]);
    assert_eq!(around("a\n        b\n    \tx\n", "x"), ["a"]);
}
