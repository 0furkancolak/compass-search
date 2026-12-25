//! How the patterns are given.

use crate::support::Workspace;

#[test]
fn smart_case_ignores_case_until_a_capital_letter_appears() {
    let workspace = Workspace::new(&[("a", "foo\nFoo\nFOO1\n")]);
    let count = |arguments: &[&str]| workspace.search(&[&["-c"], arguments].concat()).text();
    assert_eq!(count(&["-S", "foo"]), "a:3\n");
    assert_eq!(count(&["-S", "Foo"]), "a:1\n");
    assert_eq!(count(&["-S", "-F", "Foo"]), "a:1\n");
    // Capitals in the syntax are not letters to look for.
    assert_eq!(count(&["-S", r"foo\S"]), "a:1\n");
    assert_eq!(count(&["-S", "(?P<Name>foo)"]), "a:3\n");
    // One capital decides for all patterns.
    assert_eq!(count(&["-S", "-e", "foo", "-e", "X"]), "a:1\n");
    // The last of the case options wins.
    assert_eq!(count(&["-S", "-s", "foo"]), "a:1\n");
    assert_eq!(count(&["-s", "-i", "Foo"]), "a:3\n");
}

#[test]
fn patterns_are_read_from_files() {
    let workspace = Workspace::new(&[
        ("text/a", "one\ntwo\nthree\n"),
        ("p", "one\r\ntwo\n"),
        ("q", "^t.*e$"),
        ("none", ""),
    ]);
    assert_eq!(workspace.search(&["-f", "p", "text"]).text(), "text/a:1:one\ntext/a:2:two\n");
    assert_eq!(workspace.search(&["-f", "q", "-e", "one", "text"]).text(), "text/a:1:one\ntext/a:3:three\n");
    assert_eq!(workspace.search(&["-F", "-f", "q", "text"]).code, Some(1));
    // As in `grep`: no pattern matches nothing.
    assert_eq!(workspace.search(&["-f", "none", "text"]).code, Some(1));
    assert_eq!(workspace.search(&["-f", "none", "-v", "-c", "text"]).text(), "text/a:3\n");
}

#[test]
fn patterns_from_standard_input_leave_the_directory_to_search() {
    let workspace = Workspace::new(&[("a", "one\n")]);
    let result = workspace.search_input(&["-f", "-"], b"one\n");
    assert_eq!((result.text().as_str(), result.stderr.as_str()), ("a:1:one\n", ""));
}

#[test]
fn unusable_pattern_files_are_explained() {
    let workspace = Workspace::new(&[("a", "one\n")]);
    workspace.write("latin1", b"\xff\n");
    for (file, explanation) in [("missing", "missing"), ("latin1", "UTF-8")] {
        let result = workspace.search(&["-f", file, "a"]);
        assert_eq!((result.code, result.text()), (Some(2), String::new()));
        assert!(result.stderr.contains(explanation), "{result:?}");
    }
}
