//! The `--glob` filter. Its globs are relative to the current directory, however the searched
//! path is written: relative, absolute, with `..` or through a symbolic link.

use std::path::{Path, PathBuf};

use ignore::overrides::{Override, OverrideBuilder};

#[cfg(test)]
mod tests;

const CURRENT_DIRECTORY: &str = ".";

/// `base` is removed from the start of each path before it is compared with the globs.
pub fn filter(globs: &[String], base: &Path) -> Result<Override, ignore::Error> {
    let mut builder = OverrideBuilder::new(base);
    for glob in globs {
        builder.add(glob)?;
    }
    builder.build()
}

/// The current directory as it is spelled in paths found under `root`, for example `../project`
/// for the root `../project/src`. Paths elsewhere are compared as they are written.
pub fn base(root: &Path) -> PathBuf {
    let current = Path::new(CURRENT_DIRECTORY);
    current_directory_within(root)
        .filter(|base| !base.as_os_str().is_empty())
        .unwrap_or_else(|| current.to_path_buf())
}

fn current_directory_within(root: &Path) -> Option<PathBuf> {
    let current = Path::new(CURRENT_DIRECTORY).canonicalize().ok()?;
    let is_current = |path: &&Path| path.canonicalize().is_ok_and(|path| path == current);
    if let Some(base) = root.ancestors().find(is_current) {
        return Some(base.to_path_buf());
    }
    let below_root = current.strip_prefix(root.canonicalize().ok()?).ok()?;
    Some(root.join(below_root))
}
