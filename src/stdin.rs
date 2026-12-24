//! Notices text on standard input, which this program does not read.

use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::fs::FileTypeExt;

/// Whether standard input is a pipe or a regular file. Terminals, sockets and `/dev/null` are neither.
pub fn is_redirected() -> bool {
    let Ok(descriptor) = io::stdin().as_fd().try_clone_to_owned() else {
        return false;
    };
    File::from(descriptor)
        .metadata()
        .is_ok_and(|metadata| metadata.is_file() || metadata.file_type().is_fifo())
}
