//! Decides which files are searched.

use std::error::Error;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ignore::{DirEntry, Walk, WalkBuilder, WalkParallel, WalkState};

use crate::cli::{Args, Order, SortKey};
use crate::globs;
use crate::stdin;
use crate::types;

pub const CURRENT_DIRECTORY: &str = ".";

/// The path that stands for standard input.
const STANDARD_INPUT: &str = "-";

/// Goes through the files below some of the searched paths.
pub enum Walker {
    Parallel(WalkParallel),
    /// In the order of the paths, on one thread.
    ByPath(Box<Walk>),
    /// In the given order, on one thread.
    Listed(Vec<Entry>),
}

pub type Entry = Result<DirEntry, ignore::Error>;

impl Walker {
    /// Calls a visitor for each entry. Each thread gets its own visitor.
    pub fn run<V: FnMut(Entry) -> WalkState + Send>(self, new_visitor: impl Fn() -> V) {
        match self {
            Self::Parallel(walker) => walker.run(|| Box::new(new_visitor())),
            Self::ByPath(walker) => visit_all(*walker, new_visitor()),
            Self::Listed(entries) => visit_all(entries, new_visitor()),
        }
    }
}

fn visit_all(entries: impl IntoIterator<Item = Entry>, mut visit: impl FnMut(Entry) -> WalkState) {
    for entry in entries {
        if visit(entry) == WalkState::Quit {
            break;
        }
    }
}

/// What to search when no path is given: text that is piped in, as `rg` does, or else the
/// current directory.
pub fn default_root(args: &Args) -> PathBuf {
    let is_input_used_up = args.pattern_files.iter().any(|path| is_standard_input(path));
    let is_wanted = !args.files && !is_input_used_up;
    PathBuf::from(if is_wanted && stdin::is_redirected() { STANDARD_INPUT } else { CURRENT_DIRECTORY })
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
        let candidates = match args.order() {
            Order::Ascending(SortKey::Path) => groups.last_mut().map_or(&mut [][..], std::slice::from_mut),
            _ => &mut groups[..],
        };
        match candidates.iter_mut().find(|(existing, _)| *existing == settings) {
            Some((_, roots)) => roots.push(root),
            None => groups.push((settings, vec![root])),
        }
    }
    let builders = groups.iter().map(|(settings, roots)| walk_builder(args, settings, roots));
    let mut builders = builders.collect::<Result<Vec<_>, _>>()?;
    Ok(match args.order() {
        Order::None => builders.iter().map(|builder| Walker::Parallel(builder.build_parallel())).collect(),
        Order::Ascending(SortKey::Path) => builders
            .iter_mut()
            .map(|builder| Walker::ByPath(Box::new(builder.sort_by_file_name(OsStr::cmp).build())))
            .collect(),
        Order::Ascending(key) => vec![Walker::Listed(sorted_entries(&builders, key))],
        Order::Descending(key) => {
            let mut entries = sorted_entries(&builders, key);
            entries.reverse();
            vec![Walker::Listed(entries)]
        }
    })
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
fn walk_builder(args: &Args, settings: &Settings, roots: &[&Path]) -> Result<WalkBuilder, Box<dyn Error>> {
    let mut builder = WalkBuilder::new(roots[0]);
    for root in &roots[1..] {
        builder.add(root);
    }
    builder
        .standard_filters(!args.no_ignore)
        .hidden(!args.hidden)
        .require_git(settings.git_rules == GitRules::WithinRepository)
        .overrides(globs::filter(&args.globs, &settings.glob_base)?)
        .types(types::filter(&args.type_definitions, &args.types, &args.excluded_types)?)
        .max_depth(args.max_depth)
        .max_filesize(args.max_filesize)
        // Zero lets the library choose.
        .threads(args.threads.map_or(0, usize::from));
    Ok(builder)
}

/// Finds all files first, because the last one found may have to be searched first.
fn sorted_entries(builders: &[WalkBuilder], key: SortKey) -> Vec<Entry> {
    let mut entries: Vec<_> = builders.iter().flat_map(WalkBuilder::build).collect();
    entries.sort_by_cached_key(|entry| {
        let entry = entry.as_ref().ok()?;
        let time = if key == SortKey::Modified { modified(entry) } else { None };
        Some((time, entry.path().to_owned()))
    });
    entries
}

fn modified(entry: &DirEntry) -> Option<SystemTime> {
    entry.metadata().ok()?.modified().ok()
}

fn is_in_repository(path: &Path) -> bool {
    path.canonicalize().is_ok_and(|path| path.ancestors().any(|directory| directory.join(".git").exists()))
}

/// Whether the file was changed at a time the user asks for.
pub fn has_wanted_age(args: &Args, entry: &DirEntry) -> bool {
    if args.changed_within.is_none() && args.changed_before.is_none() {
        return true;
    }
    // A time in the future counts as no time ago.
    let Some(age) = modified(entry).map(|time| time.elapsed().unwrap_or_default()) else {
        return true;
    };
    args.changed_within.is_none_or(|limit| age <= limit)
        && args.changed_before.is_none_or(|limit| age > limit)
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
