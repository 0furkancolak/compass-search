//! Reads files into memory, leaving out binary and oversized ones, and turns them into UTF-8.

use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::mem;
use std::path::Path;

use memchr::memchr;

use compression::Format;
use utf16::Utf16;

mod compression;
#[cfg(test)]
mod tests;
mod utf16;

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

/// What to do with compressed data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compressed {
    Unpack,
    /// Compressed data usually contains NUL bytes, so it counts as binary.
    LeaveAsIs,
}

/// Reads a file, see [`read_text_from`].
pub fn read_text<'a>(
    path: &Path,
    compressed: Compressed,
    buffer: &'a mut Vec<u8>,
) -> Result<Option<&'a [u8]>, ReadError> {
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    read_text_from(file, size, compressed, buffer)
}

/// Reads everything into `buffer`, which is reused between files to avoid allocations.
/// `expected_size` may be wrong: files grow, and pipes report zero.
/// Returns the text, or `None` for binary data, which is data that contains a NUL byte.
pub fn read_text_from(
    mut reader: impl Read,
    expected_size: u64,
    compressed: Compressed,
    buffer: &mut Vec<u8>,
) -> Result<Option<&[u8]>, ReadError> {
    buffer.clear();
    let probed = reader.by_ref().take(PROBE_BYTES).read_to_end(buffer)?;
    let format = if compressed == Compressed::Unpack { Format::detect(buffer) } else { None };
    if let Some(format) = format {
        let start = mem::take(buffer);
        let packed = BufReader::new(start.chain(reader));
        format.unpack(packed, MAX_FILE_BYTES, buffer)?;
        check_size(buffer)?;
    } else if is_binary(buffer) && Utf16::detect(buffer).is_none() {
        return Ok(None);
    } else if probed as u64 == PROBE_BYTES {
        read_rest(reader, expected_size, buffer)?;
    }

    if let Some(encoding) = Utf16::detect(buffer) {
        *buffer = encoding.decode(buffer).into_bytes();
    }
    if is_binary(buffer) {
        return Ok(None);
    }
    Ok(Some(without_mark(buffer)))
}

/// Whether text that starts like this can be searched while it arrives. UTF-16 cannot, because it
/// has to be converted first. Returns `None` if more bytes are needed to tell.
pub fn is_utf8(start: &[u8]) -> Option<bool> {
    let is_undecided = |mark: &[u8]| mark.len() > start.len() && mark.starts_with(start);
    if [UTF8_BOM, utf16::LITTLE_ENDIAN_MARK, utf16::BIG_ENDIAN_MARK].into_iter().any(is_undecided) {
        return None;
    }
    Some(Utf16::detect(start).is_none())
}

pub fn without_mark(text: &[u8]) -> &[u8] {
    text.strip_prefix(UTF8_BOM).unwrap_or(text)
}

fn read_rest(reader: impl Read, expected_size: u64, buffer: &mut Vec<u8>) -> Result<(), ReadError> {
    if expected_size > MAX_FILE_BYTES {
        return Err(ReadError::TooLarge);
    }
    buffer.reserve(expected_size as usize);
    let allowed = MAX_FILE_BYTES - buffer.len() as u64;
    reader.take(allowed + 1).read_to_end(buffer)?;
    check_size(buffer)
}

fn check_size(buffer: &[u8]) -> Result<(), ReadError> {
    if buffer.len() as u64 > MAX_FILE_BYTES { Err(ReadError::TooLarge) } else { Ok(()) }
}

fn is_binary(bytes: &[u8]) -> bool {
    memchr(0, bytes).is_some()
}
