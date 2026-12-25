//! Reads a text in blocks of whole lines, as soon as they arrive.

use std::io::{self, Read};

use memchr::{memchr, memchr_iter, memrchr, memrchr_iter};

use crate::matches::Block;
use crate::source::{MAX_FILE_BYTES, ReadError};

#[cfg(test)]
mod tests;

const CHUNK_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Complete,
    /// A NUL byte appeared, so the text ends before the line with it.
    Binary,
}

/// The text read and not yet given up. It starts with lines that were already searched but may
/// still be needed as context.
struct Window {
    text: Vec<u8>,
    /// Where the lines not searched yet begin.
    searched: usize,
    /// Number of the first line and its position in the whole input.
    first_number: usize,
    offset: usize,
}

/// Calls `search` for each block. A block also contains up to `lines_before` earlier lines.
/// `start` is the part of the input that has already been read.
pub fn for_each_block(
    mut input: impl Read,
    start: Vec<u8>,
    lines_before: usize,
    mut search: impl FnMut(Block<'_>) -> Flow,
) -> Result<End, ReadError> {
    let mut window = Window { text: start, searched: 0, first_number: 1, offset: 0 };
    let mut unchecked = 0;
    loop {
        let has_nul = memchr(0, &window.text[unchecked..]).is_some();
        if let Some(line_break) = memrchr(b'\n', &window.text[unchecked..]).filter(|_| !has_nul) {
            let end = unchecked + line_break + 1;
            if search(window.block(end)) == Flow::Stop {
                return Ok(End::Complete);
            }
            window.give_up(end, lines_before);
        }
        if has_nul {
            return Ok(End::Binary);
        }
        if window.text.len() as u64 > MAX_FILE_BYTES {
            return Err(ReadError::TooLarge);
        }

        unchecked = window.text.len();
        if read_chunk(&mut input, &mut window.text)? == 0 {
            if window.searched < window.text.len() {
                search(window.block(window.text.len()));
            }
            return Ok(End::Complete);
        }
    }
}

impl Window {
    fn block(&self, end: usize) -> Block<'_> {
        Block {
            haystack: &self.text[..end],
            searched: self.searched,
            first_number: self.first_number,
            offset: self.offset,
        }
    }

    /// Marks the text before `end` as searched and keeps only the last lines of it.
    fn give_up(&mut self, end: usize, lines_before: usize) {
        let mut line_breaks = memrchr_iter(b'\n', &self.text[..end]);
        // The first line break from the end belongs to the last line to keep.
        let given_up = line_breaks.nth(lines_before).map_or(0, |line_break| line_break + 1);
        self.first_number += memchr_iter(b'\n', &self.text[..given_up]).count();
        self.offset += given_up;
        self.text.drain(..given_up);
        self.searched = end - given_up;
    }
}

/// Appends what is available, up to the size of a chunk. Returns zero at the end of the input.
pub fn read_chunk(input: &mut impl Read, text: &mut Vec<u8>) -> io::Result<usize> {
    let length = text.len();
    text.resize(length + CHUNK_BYTES, 0);
    let result = loop {
        match input.read(&mut text[length..]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            result => break result,
        }
    };
    text.truncate(length + result.as_ref().copied().unwrap_or(0));
    result
}
