//! Standard output shared by the search threads.

use std::env;
use std::io::{self, IsTerminal, Write};
use std::sync::{Mutex, PoisonError};

use crate::cli::Destination;

#[cfg(test)]
mod tests;

/// Writes the output of one file at a time, so that files are never mixed.
pub struct Output<W> {
    state: Mutex<State<W>>,
    /// Written between the output of two files.
    separator: &'static [u8],
}

struct State<W> {
    writer: W,
    has_written: bool,
}

impl<W: Write> Output<W> {
    pub fn new(writer: W, separator: &'static [u8]) -> Self {
        Self { state: Mutex::new(State { writer, has_written: false }), separator }
    }

    pub fn write_file(&self, text: &[u8]) -> io::Result<()> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.has_written {
            state.writer.write_all(self.separator)?;
        }
        state.has_written = true;
        state.writer.write_all(text)?;
        state.writer.flush()
    }

    /// Writes text without a separator: more about the same file, or something about all files.
    pub fn write_more(&self, text: &[u8]) -> io::Result<()> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.writer.write_all(text)?;
        state.writer.flush()
    }
}

/// Writes a short text at once.
pub fn write_unless_closed(mut writer: impl Write, text: &[u8]) -> io::Result<()> {
    match writer.write_all(text) {
        // The reader, for example `head`, has seen enough.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

pub fn stdout_destination() -> Destination {
    if !io::stdout().is_terminal() {
        return Destination::PipeOrFile;
    }
    let is_set = |name| env::var_os(name).is_some_and(|value| !value.is_empty());
    let is_dumb = env::var_os("TERM").is_none_or(|terminal| terminal == "dumb");
    if is_set("NO_COLOR") || is_dumb { Destination::PlainTerminal } else { Destination::ColorTerminal }
}
