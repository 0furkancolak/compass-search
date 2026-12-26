//! Runs the real program inside a temporary directory.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use tempfile::TempDir;

/// A search that takes longer than this is stuck.
const TIME_LIMIT: Duration = Duration::from_secs(20);

pub struct Workspace {
    directory: TempDir,
}

impl Workspace {
    pub fn new(files: &[(&str, &str)]) -> Self {
        let workspace = Self { directory: TempDir::new().unwrap() };
        for (path, content) in files {
            workspace.write(path, content.as_bytes());
        }
        workspace
    }

    pub fn path(&self) -> &Path {
        self.directory.path()
    }

    pub fn write(&self, path: &str, content: &[u8]) {
        let path = self.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_compass-search"));
        command.current_dir(self.path()).args(arguments).stdin(Stdio::null());
        // The settings of whoever runs the tests must not matter.
        command.env("HOME", self.path()).env_remove("XDG_CONFIG_HOME").env_remove("COMPASS_SEARCH_CONFIG");
        command
    }

    pub fn search(&self, arguments: &[&str]) -> SearchResult {
        SearchResult::from(self.command(arguments).output().unwrap())
    }

    /// Searches with a short text piped in.
    pub fn search_input(&self, arguments: &[&str], input: &[u8]) -> SearchResult {
        let mut command = self.command(arguments);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn().unwrap();
        // A program that does not read its input may already have closed the pipe.
        let _ = child.stdin.take().unwrap().write_all(input);
        wait_for_exit(child)
    }
}

#[derive(Debug)]
pub struct SearchResult {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl SearchResult {
    /// What the program wrote, unchanged.
    pub fn exact_text(&self) -> String {
        String::from_utf8(self.stdout.clone()).unwrap()
    }

    /// Windows writes `\` between folders. The tests expect `/` everywhere.
    pub fn text(&self) -> String {
        let text = self.exact_text();
        if cfg!(windows) { text.replace('\\', "/") } else { text }
    }

    /// Files are printed in any order, so tests compare sorted lines.
    pub fn sorted_lines(&self) -> Vec<String> {
        let mut lines: Vec<_> = self.text().lines().map(str::to_owned).collect();
        lines.sort();
        lines
    }
}

impl From<Output> for SearchResult {
    fn from(output: Output) -> Self {
        Self {
            code: output.status.code(),
            stdout: output.stdout,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }
}

/// Waits for the program to end by itself. Kills it and fails when it does not.
pub fn wait_for_exit(mut child: Child) -> SearchResult {
    let deadline = Instant::now() + TIME_LIMIT;
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("the program did not exit");
        }
        thread::sleep(Duration::from_millis(10));
    }
    SearchResult::from(child.wait_with_output().unwrap())
}
