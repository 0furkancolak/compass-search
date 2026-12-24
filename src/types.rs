//! The file types accepted by `--type`.

use std::error::Error;
use std::io::{self, Write};

use ignore::types::{Types, TypesBuilder};

#[cfg(test)]
mod tests;

pub fn filter(names: &[String]) -> Result<Types, Box<dyn Error>> {
    let mut builder = all_types();
    for name in names {
        builder.select(name);
    }
    builder.build().map_err(|error| format!("{error} (--type-list shows the valid ones)").into())
}

/// Writes one line per type: its name and the globs it stands for.
pub fn print_list(mut writer: impl Write) -> io::Result<()> {
    let lines: String = all_types()
        .definitions()
        .iter()
        .map(|definition| format!("{}: {}\n", definition.name(), definition.globs().join(", ")))
        .collect();
    match writer.write_all(lines.as_bytes()) {
        // The reader, for example `head`, has seen enough.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn all_types() -> TypesBuilder {
    let mut builder = TypesBuilder::new();
    builder.add_defaults();
    builder
}
