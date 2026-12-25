//! Links that terminals make clickable (the OSC 8 escape sequence).

use std::path::Path;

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
        let address = percent_encoded(absolute.as_os_str().as_encoded_bytes());
        Some(Self {
            opening: format!("{START}file://{address}{TERMINATOR}"),
            closing: format!("{START}{TERMINATOR}"),
        })
    }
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
