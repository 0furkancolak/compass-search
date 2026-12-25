//! Reads patterns from files, one per line.

use std::error::Error;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::walk;

const MAX_BYTES: u64 = 16 * 1024 * 1024;

pub fn read_all(paths: &[PathBuf]) -> Result<Vec<String>, Box<dyn Error>> {
    let mut patterns = Vec::new();
    for path in paths {
        let text = read(path).map_err(|error| format!("{}: {error}", path.display()))?;
        patterns.extend(text.lines().map(str::to_owned));
    }
    Ok(patterns)
}

fn read(path: &Path) -> Result<String, Box<dyn Error>> {
    let mut bytes = Vec::new();
    if walk::is_standard_input(path) {
        io::stdin().lock().take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    } else {
        File::open(path)?.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    }
    if bytes.len() as u64 > MAX_BYTES {
        return Err(format!("larger than {} MiB", MAX_BYTES / 1024 / 1024).into());
    }
    String::from_utf8(bytes).map_err(|_| "the patterns are not valid UTF-8".into())
}
