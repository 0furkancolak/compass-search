use super::*;

#[test]
fn broken_globs_are_refused() {
    assert!(glob_filter(&["*.rs".to_owned(), "!target/**".to_owned()]).is_ok());
    assert!(glob_filter(&["{a".to_owned()]).is_err());
}
