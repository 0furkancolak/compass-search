//! The file types accepted by `--type`.

use std::error::Error;
use std::io::{self, Write};

use ignore::types::{Types, TypesBuilder};

#[cfg(test)]
mod tests;

/// `definitions` have the form `name:glob`. No selected type means all files.
pub fn filter(
    definitions: &[String],
    selected: &[String],
    excluded: &[String],
) -> Result<Types, Box<dyn Error>> {
    let mut builder = all_types(definitions)?;
    for name in selected {
        builder.select(name);
    }
    for name in excluded {
        builder.negate(name);
    }
    builder.build().map_err(|error| format!("{error} (--type-list shows the valid ones)").into())
}

/// Writes one line per type: its name and the globs it stands for.
pub fn print_list(definitions: &[String], mut writer: impl Write) -> Result<(), Box<dyn Error>> {
    let lines: String = all_types(definitions)?
        .definitions()
        .iter()
        .map(|definition| format!("{}: {}\n", definition.name(), definition.globs().join(", ")))
        .collect();
    match writer.write_all(lines.as_bytes()) {
        // The reader, for example `head`, has seen enough.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => Ok(result?),
    }
}

fn all_types(definitions: &[String]) -> Result<TypesBuilder, Box<dyn Error>> {
    let mut builder = TypesBuilder::new();
    builder.add_defaults();
    for definition in definitions {
        builder
            .add_def(definition)
            .map_err(|error| format!("--type-add '{definition}': {error}, expected NAME:GLOB"))?;
    }
    Ok(builder)
}
