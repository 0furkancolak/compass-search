use super::*;

#[test]
fn comments_and_blank_lines_are_ignored() {
    let options = parse("# mine\n\n  --smart-case  \n--glob=!*.min.js\r\n").unwrap();
    assert_eq!(options, ["--smart-case", "--glob=!*.min.js"]);
}

#[test]
fn lines_without_an_option_are_refused() {
    for text in ["--hidden\npattern", "--", "--glob\n*.rs"] {
        assert!(parse(text).unwrap_err().to_string().contains("line "), "{text}");
    }
}

#[test]
fn the_default_path_follows_the_xdg_rules() {
    let path = |config_home: Option<&str>, home: Option<&str>| {
        default_path(config_home.map(Into::into), home.map(Into::into))
    };
    assert_eq!(path(Some("/c"), Some("/h")), Some("/c/compass-search/config".into()));
    assert_eq!(path(Some("relative"), Some("/h")), Some("/h/.config/compass-search/config".into()));
    assert_eq!(path(None, None), None);
}
