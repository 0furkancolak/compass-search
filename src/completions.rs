//! Completion scripts for shells.

use std::error::Error;
use std::io;

use clap::CommandFactory;
use clap_complete::Shell;

use crate::cli::Args;
use crate::output;

pub fn print(shell: Shell) -> Result<(), Box<dyn Error>> {
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut Args::command(), env!("CARGO_PKG_NAME"), &mut script);
    Ok(output::write_unless_closed(io::stdout(), &script)?)
}
