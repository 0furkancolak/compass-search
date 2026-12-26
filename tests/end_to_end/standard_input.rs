//! Searching text that is piped in.

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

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

#[cfg(unix)]
/// Node.js, for example, gives a socket to the programs it starts.
#[test]
fn a_socket_on_standard_input_is_searched() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;

    let workspace = Workspace::new(&[("a", "x in a\n")]);
    let (mut sender, receiver) = UnixStream::pair().unwrap();
    sender.write_all(b"x in socket\n").unwrap();
    drop(sender);
    let mut command = workspace.command(&["x"]);
    command.stdin(OwnedFd::from(receiver)).stdout(Stdio::piped()).stderr(Stdio::piped());
    let result = wait_for_exit(command.spawn().unwrap());
    assert_eq!((result.code, result.text().as_str()), (Some(0), "<stdin>:1:x in socket\n"));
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

#[test]
fn results_appear_while_the_input_is_still_open() {
    let workspace = Workspace::new(&[]);
    for arguments in [&["-B1", "x", "-"][..], &["--json", "x", "-"]] {
        let mut command = workspace.command(arguments);
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap()).lines();
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || output.try_for_each(|line| sender.send(line.unwrap())));

        input.write_all(b"1\nx2\nunfinished x").unwrap();
        let mut received = String::new();
        while !received.contains("x2") {
            received +=
                &lines.recv_timeout(Duration::from_secs(20)).expect("no result before the end of the input");
        }
        assert!(!received.contains("unfinished"));
        input.write_all(b"3\n").unwrap();
        while !received.contains("unfinished x3") {
            received += &lines.recv_timeout(Duration::from_secs(20)).expect("the finished line is missing");
        }
        drop(input);
        assert!(child.wait().unwrap().success());
    }
}

#[test]
fn an_endless_input_ends_with_the_last_wanted_line() {
    let workspace = Workspace::new(&[]);
    for (arguments, expected) in
        [(&["-m1", "-A1", "x", "-"][..], "<stdin>:1:x\n<stdin>-2-y\n"), (&["-l", "x", "-"], "<stdin>\n")]
    {
        let mut command = workspace.command(arguments);
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        input.write_all(b"x\ny\nx\n").unwrap();
        // The input is still open here.
        let result = wait_for_exit(child);
        assert_eq!((result.code, result.text().as_str()), (Some(0), expected));
        drop(input);
    }
}

#[test]
fn separators_in_streamed_output_are_those_of_a_file() {
    let text = b"x\n2\n3\n4\nx\nx\n7\n8\n9\nx";
    // Windows forbids `<` and `>` in the name of a file, so the names are made equal after the search.
    let workspace = Workspace::new(&[("copy", std::str::from_utf8(text).unwrap())]);
    for options in [&["-C1"][..], &["-A2"], &["-B9"], &["-c"], &["-v", "-m2"], &["--json", "-A1"]] {
        let from_file = workspace.search(&[options, &["x", "copy"]].concat()).text();
        let from_file = from_file.replace("copy", "<stdin>");
        assert_eq!(workspace.search_input(&[options, &["x", "-"]].concat(), text).text(), from_file);
    }
}
