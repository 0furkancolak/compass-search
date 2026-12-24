//! Reads files into memory, leaving out binary and oversized ones.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use memchr::memchr;

#[cfg(test)]
mod tests;

/// Each thread holds one file in memory, so this bounds the memory use.
pub const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;

/// Enough to recognise most binary files without reading them whole.
const PROBE_BYTES: u64 = 8 * 1024;

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

#[derive(Debug)]
pub enum ReadError {
    Io(io::Error),
    TooLarge,
}

impl From<io::Error> for ReadError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(formatter),
            Self::TooLarge => write!(formatter, "skipped, larger than {} MiB", MAX_FILE_BYTES / 1024 / 1024),
        }
    }
}

/// Reads the file into `buffer`, which is reused between files to avoid allocations.
/// Returns its text, or `None` for a binary file, which is one that contains a NUL byte.
pub fn read_text<'a>(path: &Path, buffer: &'a mut Vec<u8>) -> Result<Option<&'a [u8]>, ReadError> {
    buffer.clear();
    let mut file = File::open(path)?;
    let probed = (&mut file).take(PROBE_BYTES).read_to_end(buffer)?;
    if is_binary(buffer) {
        return Ok(None);
    }
    if probed as u64 == PROBE_BYTES {
        read_rest(file, buffer)?;
        if is_binary(&buffer[probed..]) {
            return Ok(None);
        }
    }
    Ok(Some(buffer.strip_prefix(UTF8_BOM).unwrap_or(buffer)))
}

fn read_rest(file: File, buffer: &mut Vec<u8>) -> Result<(), ReadError> {
    let expected = file.metadata()?.len();
    if expected > MAX_FILE_BYTES {
        return Err(ReadError::TooLarge);
    }
    buffer.reserve(expected as usize);
    // The size above can be wrong: files grow, and pipes report zero.
    let allowed = MAX_FILE_BYTES - buffer.len() as u64;
    file.take(allowed + 1).read_to_end(buffer)?;
    if buffer.len() as u64 > MAX_FILE_BYTES { Err(ReadError::TooLarge) } else { Ok(()) }
}

fn is_binary(bytes: &[u8]) -> bool {
    memchr(0, bytes).is_some()
}
