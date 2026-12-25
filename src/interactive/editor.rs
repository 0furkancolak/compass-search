//! Opens a file at a line in the editor of the user.

use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

#[cfg(test)]
mod tests;

const DEFAULT_EDITOR: &str = "vi";

/// Runs the editor and waits until it exits. Returns a message if it failed.
pub fn open(path: &Path, line_number: usize) -> Result<(), String> {
    let variable = |name| env::var(name).ok().filter(|value: &String| !value.trim().is_empty());
    let editor = variable("VISUAL").or_else(|| variable("EDITOR")).unwrap_or(DEFAULT_EDITOR.to_owned());
    let (program, arguments) = command_line(&editor, path, line_number);
    match Command::new(&program).args(arguments).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{program}: {status}")),
        Err(error) => Err(format!("{program}: {error} (set VISUAL or EDITOR to choose an editor)")),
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
    match name {
        "code" | "code-insiders" | "codium" | "cursor" | "windsurf" => {
            arguments.extend(["--goto".into(), path_with_line]);
        }
        "hx" | "helix" | "subl" | "zed" => arguments.push(path_with_line),
        _ => arguments.extend([format!("+{line_number}").into(), path.into_os_string()]),
    }
    (program, arguments)
}
