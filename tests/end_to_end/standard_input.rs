//! Searching text that is piped in.

use std::fs::File;
use std::process::{Command, Stdio};

use crate::support::{Workspace, wait_for_exit};

#[test]
fn a_dash_means_standard_input() {
    let workspace = Workspace::new(&[("a", "x in a\n"), ("-", "x in dash\n")]);
    let piped = workspace.search_input(&["x", "-"], b"1\nx\n");
    assert_eq!((piped.code, piped.text().as_str(), piped.stderr.as_str()), (Some(0), "<stdin>:2:x\n", ""));

    let mixed = workspace.search_input(&["x", "-", "a"], b"x");
    assert_eq!(mixed.sorted_lines(), ["<stdin>:1:x", "a:1:x in a"]);
    assert_eq!(workspace.search(&["x", "./-"]).text(), "./-:1:x in dash\n");
    assert_eq!(workspace.search_input(&["y", "-"], b"x").code, Some(1));
}

#[test]
fn redirected_input_is_searched_with_a_note_when_no_path_is_given() {
    let workspace = Workspace::new(&[("a", "x in a\n")]);
    let piped = workspace.search_input(&["x"], b"x in pipe\n");
    let file = File::open(workspace.path().join("a")).unwrap();
    let redirected = workspace.command(&["x"]).stdin(file).output().unwrap().into();

    for (result, text) in [(piped, "<stdin>:1:x in pipe\n"), (redirected, "<stdin>:1:x in a\n")] {
        assert_eq!((result.code, result.text().as_str()), (Some(0), text));
        assert!(result.stderr.contains("searching standard input"), "{result:?}");
    }
}

#[test]
fn a_loop_over_a_list_is_never_wrong_in_silence() {
    let workspace = Workspace::new(&[("a", "one two\n"), ("list", "one\ntwo\n")]);
    let run = |path: &str| {
        let script = format!(
            "while read -r word; do '{}' \"$word\" {path}; done < list",
            env!("CARGO_BIN_EXE_compass-search")
        );
        Command::new("sh").arg("-c").arg(script).current_dir(workspace.path()).output().unwrap()
    };
    assert!(String::from_utf8(run("").stderr).unwrap().contains("searching standard input"));
    let with_path = run("a");
    assert_eq!((with_path.stdout, with_path.stderr), (b"a:1:one two\na:1:one two\n".to_vec(), Vec::new()));
}

#[test]
fn unused_standard_input_is_left_alone() {
    let workspace = Workspace::new(&[("a", "x\n")]);
    // The pipe stays open and empty, so reading it would block.
    for (arguments, stdin) in [(&["x", "a"][..], Stdio::piped()), (&["x"], Stdio::null())] {
        let mut command = workspace.command(arguments);
        let child = command.stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let result = wait_for_exit(child);
        assert_eq!((result.code, result.text().as_str(), result.stderr.as_str()), (Some(0), "a:1:x\n", ""));
    }
}

#[test]
fn binary_input_is_reported() {
    let result = Workspace::new(&[]).search_input(&["x", "-"], b"x\0");
    assert_eq!((result.code, result.text()), (Some(1), String::new()));
    assert!(result.stderr.contains("binary"), "{result:?}");
}
