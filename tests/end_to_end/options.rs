//! What is searched and what is printed.

#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;

use crate::support::Workspace;

#[test]
fn searches_the_current_directory_with_a_regex() {
    let workspace =
        Workspace::new(&[("a.txt", "one\ntwo 22\n"), ("sub/b.txt", "three 333"), ("c.txt", "none")]);
    let result = workspace.search(&[r"\w+ \d+"]);
    assert_eq!(result.sorted_lines(), ["a.txt:2:two 22", "sub/b.txt:1:three 333"]);
    assert_eq!((result.code, result.stderr.as_str()), (Some(0), ""));
}

#[test]
fn literal_and_case_options_combine() {
    let workspace = Workspace::new(&[("a.txt", "F(X)\nf(x)\nfx\n")]);
    assert_eq!(workspace.search(&["-F", "f(x)"]).text(), "a.txt:2:f(x)\n");
    assert_eq!(workspace.search(&["-F", "-i", "f(x)"]).text(), "a.txt:1:F(X)\na.txt:2:f(x)\n");
}

#[test]
fn a_pattern_may_start_with_a_dash_after_a_double_dash() {
    let workspace = Workspace::new(&[("a.txt", "use --force\n")]);
    assert_eq!(workspace.search(&["--", "--force"]).text(), "a.txt:1:use --force\n");
}

#[test]
fn ignore_files_apply_with_and_without_a_repository() {
    let files =
        [(".gitignore", "*.log\n/build/\n!keep.log\n"), ("a.log", "x"), ("keep.log", "x"), ("build/b", "x")];
    let nested = [("sub/.gitignore", "local"), ("sub/local", "x"), ("sub/build/c", "x"), (".hidden", "x")];
    let workspace = Workspace::new(&[&files[..], &nested].concat());

    let expected = ["keep.log", "sub/build/c"];
    assert_eq!(workspace.search(&["-l", "x"]).sorted_lines(), expected);
    workspace.write(".git/HEAD", b"ref: refs/heads/main");
    assert_eq!(workspace.search(&["-l", "x"]).sorted_lines(), expected);

    let unignored = ["a.log", "build/b", "keep.log", "sub/build/c", "sub/local"];
    assert_eq!(workspace.search(&["-l", "--no-ignore", "x"]).sorted_lines(), unignored);
    assert_eq!(
        workspace.search(&["-l", "--hidden", "^x"]).sorted_lines(),
        [".hidden", "keep.log", "sub/build/c"]
    );
}

#[test]
fn ignore_files_of_parent_directories_apply() {
    let workspace = Workspace::new(&[(".gitignore", "skip"), ("sub/skip", "x"), ("sub/take", "x")]);
    let mut command = workspace.command(&["-l", "x"]);
    let output = command.current_dir(workspace.path().join("sub")).output().unwrap();
    assert_eq!(output.stdout, b"take\n");
}

#[test]
fn rules_from_above_a_repository_do_not_apply_inside_it() {
    let workspace = Workspace::new(&[(".gitignore", "*"), ("repo/.gitignore", "skip")]);
    workspace.write("repo/.git/HEAD", b"ref: refs/heads/main");
    workspace.write("repo/sub/skip", b"x");
    workspace.write("repo/sub/take", b"x");
    assert_eq!(workspace.search(&["-l", "x", "repo"]).text(), "repo/sub/take\n");
    assert_eq!(workspace.search(&["-l", "x", "repo/sub"]).text(), "repo/sub/take\n");
}

#[test]
fn each_searched_path_decides_which_rules_from_above_apply() {
    let workspace = Workspace::new(&[(".gitignore", "*.txt"), ("repo/note.txt", "x")]);
    workspace.write("repo/.git/HEAD", b"ref: refs/heads/main");
    workspace.write("plain/note.txt", b"x");
    workspace.write("plain/take", b"x");
    for roots in [["repo", "plain"], ["plain", "repo"]] {
        let result = workspace.search(&["-l", "x", roots[0], roots[1]]);
        assert_eq!(result.sorted_lines(), ["plain/take", "repo/note.txt"]);
    }
}

#[test]
fn type_and_glob_filters_select_files() {
    let workspace = Workspace::new(&[("a.rs", "x"), ("b.py", "x"), ("c.txt", "x"), ("tests/d.rs", "x")]);
    let names = |arguments: &[&str]| workspace.search(&[&["-l", "x"], arguments].concat()).sorted_lines();
    assert_eq!(names(&["-t", "rust"]), ["a.rs", "tests/d.rs"]);
    assert_eq!(names(&["-t", "rust", "-t", "py"]), ["a.rs", "b.py", "tests/d.rs"]);
    assert_eq!(names(&["-g", "*.txt"]), ["c.txt"]);
    assert_eq!(names(&["-g", "!tests/**", "-t", "rust"]), ["a.rs"]);
}

#[test]
fn globs_are_relative_to_the_current_directory_however_a_path_is_written() {
    let workspace = Workspace::new(&[("proj/src/b.rs", "x"), ("proj/tests/a.rs", "x")]);
    #[cfg(unix)]
    symlink("proj", workspace.path().join("link")).unwrap();
    let absolute = workspace.path().join("proj");
    #[cfg(unix)]
    let linked = workspace.path().join("link");
    let above = workspace.path();
    let roots = [
        Path::new("."),
        Path::new("./"),
        Path::new("src/.."),
        Path::new("../proj"),
        Path::new("./../proj/"),
        #[cfg(unix)]
        Path::new("../link"),
        Path::new(".."),
        &absolute,
        #[cfg(unix)]
        &linked,
        above,
    ];
    for root in roots {
        for glob in ["src/**", "/src/*.rs", "!tests/**", "!/tests"] {
            let output = workspace
                .command(&["-l", "-g", glob, "x"])
                .current_dir(&absolute)
                .arg(root)
                .output()
                .unwrap();
            let found = String::from_utf8(output.stdout).unwrap().replace('\\', "/");
            let names: Vec<_> = found.lines().collect();
            assert!(matches!(names[..], [name] if name.ends_with("src/b.rs")), "{root:?} {glob}: {names:?}");
        }
    }
}

#[test]
fn globs_apply_to_each_path_when_they_are_written_differently() {
    let workspace = Workspace::new(&[("src/b.rs", "x"), ("tests/a.rs", "x")]);
    let absolute = workspace.path().join("tests");
    let search = |glob| workspace.search(&["-l", "-g", glob, "x", "src", absolute.to_str().unwrap()]);
    assert_eq!(search("!tests/**").text(), "src/b.rs\n");
    let written_path = absolute.to_str().unwrap().replace('\\', "/");
    assert_eq!(search("tests/**").text(), format!("{written_path}/a.rs\n"));
}

#[test]
fn type_list_needs_no_pattern() {
    let result = Workspace::new(&[]).search(&["--type-list"]);
    assert_eq!((result.code, result.stderr.as_str()), (Some(0), ""));
    assert!(result.text().lines().any(|line| line == "rust: *.rs"));
}

#[test]
fn count_and_file_names() {
    let workspace = Workspace::new(&[("a", "x x\ny\nx\n"), ("b", "x"), ("c", "y")]);
    assert_eq!(workspace.search(&["-c", "x"]).sorted_lines(), ["a:2", "b:1"]);
    assert_eq!(workspace.search(&["-l", "x"]).sorted_lines(), ["a", "b"]);
    // Context has no meaning here and must not add separators.
    assert_eq!(workspace.search(&["-c", "-C1", "x"]).sorted_lines(), ["a:2", "b:1"]);
}

#[test]
fn context_separates_groups_and_files() {
    let workspace = Workspace::new(&[("a", "x\n2\n3\n4\nx\n"), ("b", "1\nx\n")]);
    let result = workspace.search(&["-A1", "x", "a", "b"]);
    let a = "a:1:x\na-2-2\n--\na:5:x\n";
    let b = "b:2:x\n";
    let possible = [format!("{a}--\n{b}"), format!("{b}--\n{a}")];
    assert!(possible.contains(&result.text()), "{result:?}");
}

#[test]
fn color_is_off_in_a_pipe_unless_forced() {
    let workspace = Workspace::new(&[("a", "xyz\n")]);
    assert_eq!(workspace.search(&["y"]).text(), "a:1:xyz\n");
    let colored = workspace.search(&["--color", "always", "y"]).text();
    assert_eq!(colored, "\x1b[35ma\x1b[0m:\x1b[32m1\x1b[0m:x\x1b[1;31my\x1b[0mz\n");
}

#[test]
fn output_of_files_is_never_mixed() {
    const FILES: usize = 60;
    const LINES: usize = 500;
    let workspace = Workspace::new(&[]);
    for file in 0..FILES {
        workspace.write(&format!("f{file}"), "needle in a line\n".repeat(LINES).as_bytes());
    }
    let text = workspace.search(&["-j", "8", "needle"]).text();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), FILES * LINES);
    for block in lines.chunks(LINES) {
        let name = block[0].split(':').next().unwrap();
        for (index, line) in block.iter().enumerate() {
            assert_eq!(*line, format!("{name}:{}:needle in a line", index + 1));
        }
    }
}
