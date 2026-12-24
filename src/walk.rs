//! Decides which files are searched.

use std::path::{Path, PathBuf};

use ignore::overrides::{Override, OverrideBuilder};
use ignore::types::{Types, TypesBuilder};
use ignore::{DirEntry, WalkBuilder, WalkParallel};

use crate::cli::Args;

#[cfg(test)]
mod tests;

const CURRENT_DIRECTORY: &str = ".";

/// Builds the walkers that together visit all searched paths, to be run one after the other.
///
/// Whether rules from above a repository apply is a setting of the whole walker, so paths inside
/// and outside of repositories need separate ones.
pub fn walkers(args: &Args) -> Result<Vec<WalkParallel>, ignore::Error> {
    let default_root = [PathBuf::from(CURRENT_DIRECTORY)];
    let roots = if args.paths.is_empty() { &default_root[..] } else { &args.paths };
    let (inside, outside): (Vec<&Path>, Vec<&Path>) =
        roots.iter().map(PathBuf::as_path).partition(|root| is_in_repository(root));

    let mut walkers = Vec::new();
    for (roots, rules) in [(inside, GitRules::WithinRepository), (outside, GitRules::Everywhere)] {
        walkers.extend(walker(args, &roots, rules)?);
    }
    Ok(walkers)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GitRules {
    /// Rules from above the repository are left out, as Git does.
    WithinRepository,
    /// A .gitignore counts without a repository, for example in an unpacked archive.
    Everywhere,
}

/// Returns `None` when there is nothing to walk.
fn walker(args: &Args, roots: &[&Path], rules: GitRules) -> Result<Option<WalkParallel>, ignore::Error> {
    let Some((first, others)) = roots.split_first() else {
        return Ok(None);
    };
    let mut builder = WalkBuilder::new(first);
    for root in others {
        builder.add(root);
    }
    builder
        .standard_filters(!args.no_ignore)
        .hidden(!args.hidden)
        .require_git(rules == GitRules::WithinRepository)
        .overrides(glob_filter(&args.globs)?)
        .types(type_filter(&args.types)?)
        // Zero lets the library choose.
        .threads(args.threads.map_or(0, usize::from));
    Ok(Some(builder.build_parallel()))
}

fn is_in_repository(path: &Path) -> bool {
    path.canonicalize().is_ok_and(|path| path.ancestors().any(|directory| directory.join(".git").exists()))
}

fn glob_filter(globs: &[String]) -> Result<Override, ignore::Error> {
    let mut builder = OverrideBuilder::new(CURRENT_DIRECTORY);
    for glob in globs {
        builder.add(glob)?;
    }
    builder.build()
}

fn type_filter(types: &[String]) -> Result<Types, ignore::Error> {
    let mut builder = TypesBuilder::new();
    builder.add_defaults();
    for name in types {
        builder.select(name);
    }
    builder.build()
}

/// Whether to open the entry. Named pipes and devices found on the way would block or never
/// end, so they are read only when the user names them.
pub fn is_searchable(entry: &DirEntry) -> bool {
    let is_named_by_user = entry.depth() == 0;
    entry.file_type().is_none_or(|kind| kind.is_file() || (is_named_by_user && !kind.is_dir()))
}

/// The path as shown to the user, without the `./` they did not type.
pub fn display_path<'a>(args: &Args, path: &'a Path) -> &'a Path {
    if args.paths.is_empty() { path.strip_prefix(CURRENT_DIRECTORY).unwrap_or(path) } else { path }
}
