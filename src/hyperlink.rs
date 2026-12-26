//! Links that terminals make clickable (the OSC 8 escape sequence).

use std::path::Path;

#[cfg(all(test, windows))]
mod tests;

const START: &str = "\x1b]8;;";
const TERMINATOR: &str = "\x1b\\";

/// The text to write before and after the visible text of a link.
#[derive(Clone, Debug)]
pub struct Hyperlink {
    pub opening: String,
    pub closing: String,
}

impl Hyperlink {
    /// Returns `None` if the absolute path cannot be determined.
    pub fn to_file(path: &Path) -> Option<Self> {
        let absolute = path.canonicalize().ok()?;
        let address = address(&absolute);
        Some(Self {
            opening: format!("{START}{address}{TERMINATOR}"),
            closing: format!("{START}{TERMINATOR}"),
        })
    }
}

#[cfg(unix)]
fn address(absolute: &Path) -> String {
    format!("file://{}", percent_encoded(absolute.as_os_str().as_encoded_bytes()))
}

/// `\\?\C:\a` becomes `file:///C:/a`, and `\\?\UNC\server\share` becomes `file://server/share`.
#[cfg(windows)]
fn address(absolute: &Path) -> String {
    let path = absolute.to_string_lossy().replace('\\', "/");
    if let Some(share) = path.strip_prefix("//?/UNC/") {
        return format!("file://{}", percent_encoded(share.as_bytes()));
    }
    let path = path.strip_prefix("//?/").unwrap_or(&path);
    // The colon after the drive letter stays readable.
    let (drive, folders) = path.split_once(':').unwrap_or(("", path));
    let separator = if drive.is_empty() { "" } else { ":" };
    format!("file:///{drive}{separator}{}", percent_encoded(folders.as_bytes()))
}

fn percent_encoded(path: &[u8]) -> String {
    let mut encoded = String::with_capacity(path.len());
    for &byte in path {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}
