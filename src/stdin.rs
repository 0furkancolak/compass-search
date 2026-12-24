//! Notices text that is piped in, which this program does not read.

use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::fs::FileTypeExt;

/// Whether standard input is a pipe. Terminals, files, sockets and `/dev/null` are not.
pub fn is_pipe() -> bool {
    let Ok(descriptor) = io::stdin().as_fd().try_clone_to_owned() else {
        return false;
    };
    File::from(descriptor).metadata().is_ok_and(|metadata| metadata.file_type().is_fifo())
}
