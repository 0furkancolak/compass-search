//! Reads files that hold settings or patterns. They fit in memory.

use std::error::Error;
use std::io::Read;

const MAX_BYTES: u64 = 16 * 1024 * 1024;

pub fn read_text(file: impl Read) -> Result<String, Box<dyn Error>> {
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(format!("larger than {} MiB", MAX_BYTES / 1024 / 1024).into());
    }
    String::from_utf8(bytes).map_err(|_| "not valid UTF-8".into())
}
