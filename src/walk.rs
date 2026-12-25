//! Decides which files are searched.

use std::error::Error;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use ignore::{DirEntry, Walk, WalkBuilder, WalkParallel, WalkState};

use crate::cli::{Args, SortOrder};
use crate::globs;
use crate::stdin;
use crate::types;

const CURRENT_DIRECTORY: &str = ".";

/// The path that stands for standard input.
const STANDARD_INPUT: &str = "-";

/// Goes through the files below some of the searched paths.
pub enum Walker {
    Parallel(WalkParallel),
    /// In the order of the paths, on one thread.
    Sorted(Box<Walk>),
}

type Entry = Result<DirEntry, ignore::Error>;

impl Walker {
    /// Calls a visitor for each entry. Each thread gets its own visitor.
    pub fn run<V: FnMut(Entry) -> WalkState + Send>(self, new_visitor: impl Fn() -> V) {
        match self {
            Self::Parallel(walker) => walker.run(|| Box::new(new_visitor())),
            Self::Sorted(mut walker) => {
                let mut visit = new_visitor();
                while walker.next().is_some_and(|entry| visit(entry) != WalkState::Quit) {}
            }
        }
    }
}

/// What to search when no path is given: text that is piped in, as `rg` does, or else the
/// current directory.
pub fn default_root(args: &Args) -> PathBuf {
    let is_input_used_up = args.pattern_files.iter().any(|path| is_standard_input(path));
    PathBuf::from(if stdin::is_redirected() && !is_input_used_up {
        STANDARD_INPUT
    } else {
        CURRENT_DIRECTORY
    })
}

pub fn is_standard_input(root: &Path) -> bool {
    root == Path::new(STANDARD_INPUT)
}

/// Builds the walkers that together visit all searched paths, to be run one after the other.
/// One walker applies the same settings to all of its paths, so different settings need separate ones.
pub fn walkers(args: &Args, roots: &[PathBuf]) -> Result<Vec<Walker>, Box<dyn Error>> {
    let mut groups: Vec<(Settings, Vec<&Path>)> = Vec::new();
    for root in roots {
        let settings = Settings::for_root(root, args);
        // Sorted output keeps the order of the paths, so only neighbours may be joined.
        let candidates = match args.sort {
            SortOrder::None => &mut groups[..],
            SortOrder::Path => groups.last_mut().map_or(&mut [][..], std::slice::from_mut),
        };
        match candidates.iter_mut().find(|(existing, _)| *existing == settings) {
            Some((_, roots)) => roots.push(root),
            None => groups.push((settings, vec![root])),
        }
    }
    groups.iter().map(|(settings, roots)| walker(args, settings, roots)).collect()
}

/// The settings that depend on the searched path.
#[derive(Debug, PartialEq, Eq)]
struct Settings {
    git_rules: GitRules,
    glob_base: PathBuf,
}

impl Settings {
    fn for_root(root: &Path, args: &Args) -> Self {
        Self {
            git_rules: if is_in_repository(root) { GitRules::WithinRepository } else { GitRules::Everywhere },
            glob_base: if args.globs.is_empty() { PathBuf::new() } else { globs::base(root) },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GitRules {
    /// Rules from above the repository are left out, as Git does.
    WithinRepository,
    /// A .gitignore counts without a repository, for example in an unpacked archive.
    Everywhere,
}

/// `roots` must not be empty.
fn walker(args: &Args, settings: &Settings, roots: &[&Path]) -> Result<Walker, Box<dyn Error>> {
    let mut builder = WalkBuilder::new(roots[0]);
    for root in &roots[1..] {
        builder.add(root);
    }
    builder
        .standard_filters(!args.no_ignore)
        .hidden(!args.hidden)
        .require_git(settings.git_rules == GitRules::WithinRepository)
        .overrides(globs::filter(&args.globs, &settings.glob_base)?)
        .types(types::filter(&args.types)?)
        // Zero lets the library choose.
        .threads(args.threads.map_or(0, usize::from));
    Ok(match args.sort {
        SortOrder::None => Walker::Parallel(builder.build_parallel()),
        SortOrder::Path => Walker::Sorted(Box::new(builder.sort_by_file_name(OsStr::cmp).build())),
    })
}

fn is_in_repository(path: &Path) -> bool {
    path.canonicalize().is_ok_and(|path| path.ancestors().any(|directory| directory.join(".git").exists()))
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
