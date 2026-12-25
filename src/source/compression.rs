//! Unpacks gzip and Zstandard data, which is recognised by its first bytes.

use std::io::{self, BufRead, Read};

use flate2::bufread::MultiGzDecoder;
use ruzstd::decoding::StreamingDecoder;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Gzip,
    Zstandard,
}

impl Format {
    pub fn detect(data: &[u8]) -> Option<Self> {
        if data.starts_with(b"\x1f\x8b") {
            Some(Self::Gzip)
        } else if data.starts_with(b"\x28\xb5\x2f\xfd") {
            Some(Self::Zstandard)
        } else {
            None
        }
    }

    /// Appends the unpacked data to `output`, but stops shortly after `limit` bytes: a tiny file
    /// can unpack to an enormous one.
    pub fn unpack(self, packed: impl BufRead, limit: u64, output: &mut Vec<u8>) -> io::Result<()> {
        match self {
            Self::Gzip => MultiGzDecoder::new(packed).take(limit + 1).read_to_end(output).map(drop),
            Self::Zstandard => unpack_zstandard(packed, limit, output),
        }
    }
}

/// The decoder handles one frame at a time, but a file may consist of several.
fn unpack_zstandard(mut packed: impl BufRead, limit: u64, output: &mut Vec<u8>) -> io::Result<()> {
    while !packed.fill_buf()?.is_empty() && output.len() as u64 <= limit {
        let decoder = StreamingDecoder::new(&mut packed).map_err(io::Error::other)?;
        let remaining = limit + 1 - output.len() as u64;
        decoder.take(remaining).read_to_end(output)?;
    }
    Ok(())
}
