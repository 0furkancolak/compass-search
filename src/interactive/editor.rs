//! Opens a file at a line in the editor of the user.

use std::env;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus};

#[cfg(test)]
mod tests;

const DEFAULT_EDITOR: &str = if cfg!(windows) { "notepad" } else { "vi" };

/// Runs the editor and waits until it exits. Returns a message if it failed.
pub fn open(path: &Path, line_number: usize) -> Result<(), String> {
    let variable = |name| env::var(name).ok().filter(|value: &String| !value.trim().is_empty());
    let editor = variable("VISUAL").or_else(|| variable("EDITOR")).unwrap_or(DEFAULT_EDITOR.to_owned());
    let (program, arguments) = command_line(&editor, path, line_number);
    match start(&program, &arguments) {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{program}: {status}")),
        Err(error) => Err(format!("{program}: {error} (set VISUAL or EDITOR to choose an editor)")),
    }
}

fn start(program: &str, arguments: &[OsString]) -> io::Result<ExitStatus> {
    let result = Command::new(program).args(arguments).status();
    match result {
        // VS Code and others install a `.cmd` script, which Windows does not find by its short name.
        Err(error) if cfg!(windows) && error.kind() == io::ErrorKind::NotFound => {
            Command::new(format!("{program}.cmd")).args(arguments).status().map_err(|_| error)
        }
        result => result,
    }
}

/// `editor` may contain options, separated by spaces.
fn command_line(editor: &str, path: &Path, line_number: usize) -> (String, Vec<OsString>) {
    let mut words = editor.split_whitespace();
    let program = words.next().unwrap_or(DEFAULT_EDITOR).to_owned();
    let mut arguments: Vec<OsString> = words.map(Into::into).collect();

    // A relative path could look like an option.
    let path = if path.is_absolute() { path.to_owned() } else { Path::new(".").join(path) };
    let mut path_with_line = path.clone().into_os_string();
    path_with_line.push(format!(":{line_number}"));

    let name = Path::new(&program).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let name = name.strip_suffix(".exe").unwrap_or(name);
    match name {
        "code" | "code-insiders" | "codium" | "cursor" | "windsurf" => {
            arguments.extend(["--goto".into(), path_with_line]);
        }
        // Notepad cannot jump to a line.
        "notepad" => arguments.push(path.into_os_string()),
        "hx" | "helix" | "subl" | "zed" => arguments.push(path_with_line),
        _ => arguments.extend([format!("+{line_number}").into(), path.into_os_string()]),
    }
    (program, arguments)
}
