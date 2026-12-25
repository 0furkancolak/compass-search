use super::*;

fn compile_one(pattern: &str, options: Options) -> Result<Regex, PatternError> {
    compile(&[pattern.to_owned()], options)
}

fn regex(pattern: &str) -> Regex {
    compile_one(pattern, Options::default()).unwrap()
}

fn matches(regex: &Regex, haystack: &[u8]) -> Vec<(usize, usize)> {
    regex.find_iter(haystack).map(|found| (found.start(), found.end())).collect()
}

#[test]
fn literal_syntax_disables_metacharacters() {
    let regex = compile_one("a.b(", Options { syntax: Syntax::Literal, ..Options::default() }).unwrap();
    assert_eq!(matches(&regex, b"axb( a.b("), [(5, 9)]);
}

#[test]
fn ignore_case_covers_unicode_letters() {
    let regex =
        compile_one("ÖĞE", Options { case_mode: CaseMode::Insensitive, ..Options::default() }).unwrap();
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
fn explicit_line_breaks_need_a_multi_line_search() {
    let literal = Options { syntax: Syntax::Literal, ..Options::default() };
    assert!(matches!(compile_one(r"a\nb", Options::default()), Err(PatternError::LineBreak)));
    assert!(matches!(compile_one("a\nb", literal), Err(PatternError::LineBreak)));

    for options in [Options::default(), literal] {
        let regex = compile_one("a\nb", Options { reach: Reach::MultiLine, ..options }).unwrap();
        assert_eq!(matches(&regex, b"a\nb"), [(0, 3)]);
    }
}

#[test]
fn broken_and_oversized_patterns_are_refused() {
    let compile = |pattern| compile_one(pattern, Options::default());
    assert!(matches!(compile("(unclosed"), Err(PatternError::Invalid(_))));
    assert!(matches!(compile(r"(\w{999}){999}"), Err(PatternError::TooLarge)));
}

#[test]
fn any_of_several_patterns_matches() {
    let patterns = ["b".to_owned(), "a|(?i)c".to_owned()];
    let regex = compile(&patterns, Options::default()).unwrap();
    assert_eq!(matches(&regex, b"abCB"), [(0, 1), (1, 2), (2, 3)]);
}

#[test]
fn whole_words_apply_to_every_alternative() {
    let words = Options { boundary: Boundary::WholeWord, ..Options::default() };
    let regex = compile_one("a|ab|-", words).unwrap();
    assert_eq!(matches(&regex, "ab a abc ab_ aş -".as_bytes()), [(0, 2), (3, 4), (17, 18)]);
}
