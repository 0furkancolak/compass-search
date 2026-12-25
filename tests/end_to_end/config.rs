//! The settings file and the completion scripts.

use std::process::Command;

use crate::support::{SearchResult, Workspace};

const FILES: [(&str, &str); 3] =
    [("a.rs", "Word word\n"), (".hidden", "word\n"), ("home/.config/compass-search/config", "")];

fn search_with(workspace: &Workspace, config: &str, arguments: &[&str]) -> SearchResult {
    workspace.write("home/.config/compass-search/config", config.as_bytes());
    let mut command = workspace.command(arguments);
    command.env("HOME", workspace.path().join("home"));
    run(&mut command)
}

fn run(command: &mut Command) -> SearchResult {
    SearchResult::from(command.output().unwrap())
}

#[test]
fn the_config_file_adds_options_that_the_command_line_overrides() {
    let workspace = Workspace::new(&FILES);
    let config = "# always\n--ignore-case\n--only-matching\n--max-count=0\n";
    assert_eq!(search_with(&workspace, config, &["WORD"]).code, Some(1));
    assert_eq!(search_with(&workspace, config, &["-m1", "WORD"]).text(), "a.rs:1:Word\na.rs:1:word\n");
    assert_eq!(search_with(&workspace, config, &["-m1", "-s", "word"]).text(), "a.rs:1:word\n");
    assert_eq!(search_with(&workspace, config, &["--no-config", "word"]).text(), "a.rs:1:Word word\n");
}

#[test]
fn a_config_file_in_the_searched_directory_has_no_effect() {
    let workspace = Workspace::new(&[("compass-search/config", "--hidden"), (".compass-search", "--hidden")]);
    workspace.write(".hidden", b"word");
    assert_eq!(workspace.search(&["word"]).code, Some(1));
}

#[test]
fn a_wrong_config_file_is_an_error_that_names_the_file() {
    let workspace = Workspace::new(&FILES);
    let cases = [
        ("word\n", "line 1"),
        ("--unknown\n", "--unknown"),
        // This must not take the pattern of the command line as its value.
        ("--max-count\n", "--max-count"),
        ("--replace\n", "--end-of-config"),
        ("--regexp=x\n", "pattern"),
        ("--files\n", "--files"),
        ("--json\n", "--no-config"),
    ];
    for (config, message) in cases {
        let result = search_with(&workspace, config, &["-c", "word"]);
        assert_eq!((result.code, result.text().as_str()), (Some(2), ""), "{config}");
        assert!(result.stderr.contains(message), "{config}: {}", result.stderr);
        assert!(result.stderr.contains("compass-search/config"), "{config}: {}", result.stderr);
        assert_eq!(search_with(&workspace, config, &["--no-config", "word"]).code, Some(0));
    }
}

#[test]
fn a_config_file_named_by_the_environment_must_exist() {
    let workspace = Workspace::new(&FILES);
    workspace.write("own", b"--hidden");
    let mut command = workspace.command(&["-c", "word"]);
    let found = run(command.env("COMPASS_SEARCH_CONFIG", workspace.path().join("own")));
    assert_eq!(found.sorted_lines(), [".hidden:1", "a.rs:1"]);

    let missing = run(command.env("COMPASS_SEARCH_CONFIG", workspace.path().join("missing")));
    assert_eq!(missing.code, Some(2));
    assert!(missing.stderr.contains("missing"));
}

#[test]
fn completion_scripts_know_the_options() {
    let workspace = Workspace::new(&[]);
    for shell in ["bash", "zsh", "fish"] {
        let result = workspace.search(&["--completions", shell]);
        assert_eq!((result.code, result.stderr.as_str()), (Some(0), ""));
        assert!(result.text().contains("heading-context"), "{shell}");
    }
    assert_eq!(workspace.search(&["--completions", "unknown"]).code, Some(2));
}
