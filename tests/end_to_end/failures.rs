//! Exit codes, damaged input and interrupted output.

use std::fs::File;
use std::io::Read;
use std::os::unix::fs::symlink;
use std::process::{Command, Stdio};

use crate::support::{Workspace, wait_for_exit};

#[test]
fn exit_codes_follow_grep() {
    let workspace = Workspace::new(&[("a", "x\n")]);
    assert_eq!(workspace.search(&["x"]).code, Some(0));

    let nothing = workspace.search(&["absent"]);
    assert_eq!((nothing.code, nothing.text(), nothing.stderr.as_str()), (Some(1), String::new(), ""));
}

#[test]
fn wrong_usage_is_explained_and_exits_with_2() {
    let workspace = Workspace::new(&[("a", "x\n")]);
    let cases: [(&[&str], &str); 9] = [
        (&["(open"], "unclosed group"),
        (&[r"a\nb"], "line break"),
        (&[r"(\w{999}){999}"], "too large"),
        (&["-t", "klingon", "x"], "klingon"),
        (&["-t", "klingon", "x"], "--type-list"),
        (&["--type-list", "x"], "cannot be used with"),
        (&["-g", "{a", "x"], "{a"),
        (&["-c", "-l", "x"], "cannot be used with"),
        (&[], "PATTERN"),
    ];
    for (arguments, explanation) in cases {
        let result = workspace.search(arguments);
        assert_eq!((result.code, result.text()), (Some(2), String::new()), "{arguments:?}");
        assert!(result.stderr.contains(explanation), "{result:?}");
    }
}

#[test]
fn an_unreadable_path_does_not_stop_the_others() {
    let workspace = Workspace::new(&[("a", "x\n")]);
    symlink("loop", workspace.path().join("loop")).unwrap();
    for unreadable in ["missing", "loop"] {
        let result = workspace.search(&["x", unreadable, "a"]);
        assert_eq!((result.code, result.text().as_str()), (Some(2), "a:1:x\n"));
        assert!(result.stderr.contains(unreadable), "{result:?}");
    }
}

#[test]
fn a_dash_is_refused_as_standard_input() {
    let workspace = Workspace::new(&[("a", "x\n"), ("-", "x\n")]);
    let result = workspace.search(&["x", "-", "a"]);
    assert_eq!((result.code, result.text().as_str()), (Some(2), "a:1:x\n"));
    assert!(result.stderr.contains("standard input is not supported"), "{result:?}");
    assert_eq!(workspace.search(&["x", "./-"]).text(), "./-:1:x\n");
}

#[test]
fn unread_standard_input_without_a_path_causes_a_warning_only() {
    let workspace = Workspace::new(&[("a", "x\n")]);
    let search_with = |arguments: &[&str], stdin: Stdio| {
        let mut command = workspace.command(arguments);
        // The pipe stays open and empty, so reading it would block.
        wait_for_exit(command.stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap())
    };

    let file = || Stdio::from(File::open(workspace.path().join("a")).unwrap());

    for warned in [search_with(&["x"], Stdio::piped()), search_with(&["x"], file())] {
        assert_eq!((warned.code, warned.text().as_str()), (Some(0), "a:1:x\n"));
        assert!(warned.stderr.contains("standard input is not read"), "{warned:?}");
    }
    for quiet in [
        search_with(&["x", "a"], Stdio::piped()),
        search_with(&["x"], Stdio::null()),
        search_with(&["x", "a"], file()),
    ] {
        assert_eq!((quiet.code, quiet.text().as_str(), quiet.stderr.as_str()), (Some(0), "a:1:x\n", ""));
    }
}

#[test]
fn binary_files_are_skipped() {
    let workspace = Workspace::new(&[("text", "x\n")]);
    workspace.write("early", b"x\n\0");
    workspace.write("late", &[&b"x\n".repeat(20_000)[..], b"\0"].concat());
    assert_eq!(workspace.search(&["x"]).text(), "text:1:x\n");
}

#[test]
fn invalid_utf8_is_searched_and_printed_unchanged() {
    let workspace = Workspace::new(&[]);
    workspace.write("a", b"\xff\xfe needle \xc3\n\xf0needle\n");
    let result = workspace.search(&["needle"]);
    assert_eq!(result.code, Some(0));
    assert_eq!(result.stdout, b"a:1:\xff\xfe needle \xc3\na:2:\xf0needle\n");
}

#[test]
fn very_long_lines_are_printed_whole_or_shortened() {
    let long = format!("{}needle{}", "a".repeat(5_000_000), "b".repeat(5_000_000));
    let workspace = Workspace::new(&[("a", &long)]);
    assert_eq!(workspace.search(&["needle"]).text(), format!("a:1:{long}\n"));

    let shortened = workspace.search(&["--max-columns", "40", "needle"]).text();
    assert!(shortened.contains("aneedleb") && shortened.len() < 120, "{shortened}");
}

#[test]
fn a_closed_pipe_ends_the_search_quietly() {
    let workspace = Workspace::new(&[]);
    for file in 0..50 {
        workspace.write(&format!("f{file}"), "x\n".repeat(50_000).as_bytes());
    }
    let mut child = workspace.command(&["x"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    stdout.read_exact(&mut [0; 10]).unwrap();
    drop(stdout);

    let result = wait_for_exit(child);
    assert_eq!((result.code, result.stderr.as_str()), (Some(0), ""));
}

#[test]
fn a_named_pipe_in_the_tree_does_not_block_the_search() {
    let workspace = Workspace::new(&[("a", "x\n")]);
    let status = Command::new("mkfifo").arg(workspace.path().join("pipe")).status().unwrap();
    assert!(status.success());

    let child = workspace.command(&["x"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let result = wait_for_exit(child);
    assert_eq!((result.code, result.text().as_str()), (Some(0), "a:1:x\n"));
}

#[test]
fn links_are_followed_only_when_named() {
    let workspace = Workspace::new(&[("real/a", "x\n")]);
    symlink("real", workspace.path().join("link")).unwrap();
    assert_eq!(workspace.search(&["-l", "x"]).text(), "real/a\n");
    assert_eq!(workspace.search(&["-l", "x", "link"]).text(), "link/a\n");
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_is_reported() {
    let workspace = Workspace::new(&[("a", "x\n")]);
    let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
    let child = workspace.command(&["x"]).stdout(full).stderr(Stdio::piped()).spawn().unwrap();
    let result = wait_for_exit(child);
    assert_eq!(result.code, Some(2));
    assert!(result.stderr.contains("standard output"), "{result:?}");
}
