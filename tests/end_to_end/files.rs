//! Which files are searched, and in which order.

use std::fs::File;
use std::time::{Duration, SystemTime};

use crate::support::Workspace;

const HOUR: Duration = Duration::from_secs(60 * 60);

/// Files that were changed one, two and three hours ago.
fn aged() -> Workspace {
    let workspace = Workspace::new(&[("b/one", "x"), ("a/two", "x"), ("three", "x")]);
    for (path, hours) in [("b/one", 1), ("a/two", 2), ("three", 3)] {
        let file = File::options().write(true).open(workspace.path().join(path)).unwrap();
        file.set_modified(SystemTime::now() - hours * HOUR).unwrap();
    }
    workspace
}

#[test]
fn files_lists_what_would_be_searched() {
    let workspace = Workspace::new(&[("a.rs", ""), ("b.py", ""), ("c.log", ""), (".gitignore", "*.log")]);
    workspace.write("data.rs", b"\0");
    assert_eq!(workspace.search(&["--files"]).sorted_lines(), ["a.rs", "b.py", "data.rs"]);
    assert_eq!(workspace.search(&["--files", "-t", "py"]).text(), "b.py\n");
    // There is no pattern, so every argument is a path.
    assert_eq!(workspace.search(&["--files", "a.rs", "b.py"]).sorted_lines(), ["a.rs", "b.py"]);
    assert_eq!(workspace.search(&["--files", "-t", "c"]).code, Some(1));
}

#[test]
fn files_without_match_are_listed() {
    let workspace = Workspace::new(&[("a", "x"), ("b", "y"), ("c", "")]);
    let result = workspace.search(&["--files-without-match", "x"]);
    assert_eq!((result.code, result.sorted_lines()), (Some(0), vec!["b".to_owned(), "c".to_owned()]));
    assert_eq!(workspace.search(&["--files-without-match", "x", "a"]).code, Some(1));
}

#[test]
fn types_can_be_excluded_and_defined() {
    let workspace = Workspace::new(&[("a.rs", "x"), ("b.py", "x"), ("c.mine", "x")]);
    let names = |arguments: &[&str]| workspace.search(&[&["-l", "x"], arguments].concat()).sorted_lines();
    assert_eq!(names(&["-T", "rust"]), ["b.py", "c.mine"]);
    assert_eq!(
        names(&["--type-add", "own:*.mine", "--type-add", "own:*.py", "-t", "own"]),
        ["b.py", "c.mine"]
    );

    let list = workspace.search(&["--type-add", "own:*.mine", "--type-list"]).text();
    assert!(list.contains("own: *.mine\n") && list.contains("rust: *.rs\n"));
}

#[test]
fn depth_and_size_are_limited() {
    let workspace = Workspace::new(&[("a", "x"), ("d/b", "x"), ("d/e/c", "x"), ("big", &"x".repeat(2049))]);
    let names = |arguments: &[&str]| workspace.search(&[&["-l", "x"], arguments].concat()).sorted_lines();
    assert_eq!(names(&["--max-depth", "2"]), ["a", "big", "d/b"]);
    assert_eq!(names(&["--max-filesize", "2K"]), ["a", "d/b", "d/e/c"]);
    // As in `rg`: a file that is named by the user is searched whatever its size.
    assert_eq!(names(&["--max-filesize", "2K", "big"]), ["big"]);
}

#[test]
fn files_are_selected_by_age() {
    let workspace = aged();
    let names = |arguments: &[&str]| workspace.search(&[&["-l", "x"], arguments].concat()).sorted_lines();
    assert_eq!(names(&["--changed-within", "150m"]), ["a/two", "b/one"]);
    assert_eq!(names(&["--changed-before", "90m"]), ["a/two", "three"]);
    assert_eq!(names(&["--changed-before", "90m", "--changed-within", "1d"]), ["a/two", "three"]);
}

#[test]
fn output_is_sorted_by_time_and_in_reverse() {
    let workspace = aged();
    let names = |arguments: &[&str]| workspace.search(&[&["-l", "x"], arguments].concat()).text();
    assert_eq!(names(&["--sort", "modified"]), "three\na/two\nb/one\n");
    assert_eq!(names(&["--sortr", "modified"]), "b/one\na/two\nthree\n");
    assert_eq!(names(&["--sortr", "path"]), "three\nb/one\na/two\n");
    // The order holds across all searched paths.
    assert_eq!(names(&["--sort", "modified", "b", "three", "a"]), "three\na/two\nb/one\n");
}
