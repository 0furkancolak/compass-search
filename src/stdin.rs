//! Finds out whether text is waiting on standard input.

/// Whether standard input is a pipe, a socket or a regular file, as opposed to a terminal or `/dev/null`.
#[cfg(unix)]
pub fn is_redirected() -> bool {
    use std::fs::File;
    use std::os::fd::AsFd;
    use std::os::unix::fs::FileTypeExt;

    let Ok(descriptor) = std::io::stdin().as_fd().try_clone_to_owned() else {
        return false;
    };
    File::from(descriptor).metadata().is_ok_and(|metadata| {
        let kind = metadata.file_type();
        kind.is_file() || kind.is_fifo() || kind.is_socket()
    })
}

/// Whether standard input is a pipe, a socket or a file, as opposed to a console or `NUL`.
#[cfg(windows)]
pub fn is_redirected() -> bool {
    use winapi_util::HandleRef;
    winapi_util::file::typ(HandleRef::stdin()).is_ok_and(|kind| kind.is_pipe() || kind.is_disk())
}
