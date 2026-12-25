//! Reads patterns from files, one per line.

use std::error::Error;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use crate::small_file;
use crate::walk;

pub fn read_all(paths: &[PathBuf]) -> Result<Vec<String>, Box<dyn Error>> {
    let mut patterns = Vec::new();
    for path in paths {
        let text = read(path).map_err(|error| format!("{}: {error}", path.display()))?;
        patterns.extend(text.lines().map(str::to_owned));
    }
    Ok(patterns)
}

fn read(path: &Path) -> Result<String, Box<dyn Error>> {
    if walk::is_standard_input(path) {
        small_file::read_text(io::stdin().lock())
    } else {
        small_file::read_text(File::open(path)?)
    }
}
