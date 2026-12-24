use super::*;

fn regex(pattern: &str) -> Regex {
    compile(pattern, Syntax::Regex, CaseMode::Sensitive).unwrap()
}

fn matches(regex: &Regex, haystack: &[u8]) -> Vec<(usize, usize)> {
    regex.find_iter(haystack).map(|found| (found.start(), found.end())).collect()
}

#[test]
fn literal_syntax_disables_metacharacters() {
    let regex = compile("a.b(", Syntax::Literal, CaseMode::Sensitive).unwrap();
    assert_eq!(matches(&regex, b"axb( a.b("), [(5, 9)]);
}

#[test]
fn ignore_case_covers_unicode_letters() {
    let regex = compile("ÖĞE", Syntax::Literal, CaseMode::Insensitive).unwrap();
    assert!(regex.is_match("öğe"));
    assert!(!regex.is_match("oge"));
}

#[test]
fn classes_do_not_consume_line_breaks() {
    assert_eq!(matches(&regex(r"a\s+b"), b"a\nb a b"), [(4, 7)]);
    assert_eq!(matches(&regex("[^x]+"), b"ab\ncd"), [(0, 2), (3, 5)]);
    assert_eq!(matches(&regex("(?s).+"), b"ab\ncd"), [(0, 2), (3, 5)]);
    assert_eq!(matches(&regex("(?s-u).+"), b"ab\n\xff"), [(0, 2), (3, 4)]);
}

#[test]
fn text_anchors_apply_to_every_line() {
    for pattern in ["^b$", r"\Ab\z", "(?m)^b$"] {
        assert_eq!(matches(&regex(pattern), b"a\nb\nc"), [(2, 3)], "{pattern}");
    }
}

#[test]
fn crlf_flag_applies_to_line_anchors() {
    for pattern in ["(?R)^b$", "(?Rm)^b$"] {
        assert_eq!(matches(&regex(pattern), b"a\r\nb\r\nc"), [(3, 4)], "{pattern}");
    }
    assert_eq!(matches(&regex("^b$"), b"a\r\nb\r\nc"), []);
}

#[test]
fn explicit_line_breaks_are_refused() {
    assert!(matches!(compile(r"a\nb", Syntax::Regex, CaseMode::Sensitive), Err(PatternError::LineBreak)));
    assert!(matches!(compile("a\nb", Syntax::Literal, CaseMode::Sensitive), Err(PatternError::LineBreak)));
}

#[test]
fn broken_and_oversized_patterns_are_refused() {
    let compile = |pattern| compile(pattern, Syntax::Regex, CaseMode::Sensitive);
    assert!(matches!(compile("(unclosed"), Err(PatternError::Invalid(_))));
    assert!(matches!(compile(r"(\w{999}){999}"), Err(PatternError::TooLarge)));
}
