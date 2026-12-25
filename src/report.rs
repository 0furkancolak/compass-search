//! Messages on standard error.

use std::fmt::Display;
use std::io::{self, Write};

/// Reports a problem without panicking when standard error itself is closed.
pub fn error(message: &dyn Display) {
    let _ = writeln!(io::stderr(), "compass-search: {message}");
}
