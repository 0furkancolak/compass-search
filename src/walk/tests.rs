use super::*;

#[test]
fn unknown_types_and_broken_globs_are_refused() {
    assert!(type_filter(&["rust".to_owned()]).is_ok());
    assert!(type_filter(&["no-such-type".to_owned()]).is_err());
    assert!(glob_filter(&["*.rs".to_owned(), "!target/**".to_owned()]).is_ok());
    assert!(glob_filter(&["{a".to_owned()]).is_err());
}
