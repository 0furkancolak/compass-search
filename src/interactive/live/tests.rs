use std::fs;
use std::sync::mpsc;

use clap::Parser;
use tempfile::TempDir;

use super::*;
use crate::search;

struct Found {
    hits: Vec<Hit>,
    end: SearchEnd,
}

fn matcher(args: &Args, pattern: &str) -> Matcher {
    search::matcher(args, &[pattern.to_owned()]).unwrap()
}

fn find(directory: &Path, pattern: &str) -> Found {
    let args =
        Args::try_parse_from(["compass-search".as_ref(), "x".as_ref(), directory.as_os_str()]).unwrap();
    let (sender, updates) = mpsc::channel();
    super::search(&args, &matcher(&args, pattern), &Tickets::default().next(), &sender);
    drop(sender);
    let mut found = Found { hits: Vec::new(), end: SearchEnd::default() };
    for update in updates {
        match update.content {
            Content::Hits(hits) => found.hits.extend(hits),
            Content::SearchEnd(end) => found.end = end,
            Content::Preview(_) => panic!("nobody asked for a preview"),
        }
    }
    found
}

#[test]
fn hits_have_their_place_and_text() {
    let directory = TempDir::new().unwrap();
    let file = directory.path().join("a.txt");
    fs::write(&file, "one\n  two x\n").unwrap();
    fs::write(directory.path().join(".hidden"), "x").unwrap();
    let found = find(directory.path(), "x");
    assert_eq!(found.hits.len(), 1);
    assert_eq!((&found.hits[0].path, found.hits[0].line_number), (&file, 2));
    let text: Vec<_> = found.hits[0].text.iter().map(|part| (part.text.as_str(), part.is_match)).collect();
    assert_eq!(text, [("two ", false), ("x", true)]);
    assert!(!found.end.is_truncated);
}

#[test]
fn the_number_of_hits_is_limited() {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("exact"), "x\n".repeat(MAX_HITS)).unwrap();
    let found = find(directory.path(), "x");
    assert_eq!((found.hits.len(), found.end.is_truncated), (MAX_HITS, false));

    fs::write(directory.path().join("more"), "x\n".repeat(MAX_HITS)).unwrap();
    let found = find(directory.path(), "x");
    assert_eq!((found.hits.len(), found.end.is_truncated), (MAX_HITS, true));
}

#[test]
fn unreadable_paths_are_counted() {
    let directory = TempDir::new().unwrap();
    assert_eq!(find(&directory.path().join("missing"), "x").end.skipped_files, 1);
}

#[test]
fn an_outdated_search_finds_nothing_more() {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("a"), "x").unwrap();
    let args = Args::try_parse_from(["".as_ref(), "x".as_ref(), directory.path().as_os_str()]).unwrap();
    let mut tickets = Tickets::default();
    let ticket = tickets.next();
    tickets.cancel();
    let (sender, updates) = mpsc::channel();
    super::search(&args, &matcher(&args, "x"), &ticket, &sender);
    drop(sender);
    assert!(updates.iter().all(|update| !matches!(update.content, Content::Hits(_))));
}

fn preview(path: &Path, line_number: usize) -> Preview {
    let args = Args::try_parse_from(["", "x"]).unwrap();
    let (sender, updates) = mpsc::channel();
    let ticket = Tickets::default().next();
    load_preview(path, line_number, Compressed::LeaveAsIs, &matcher(&args, "x"), &ticket, &sender);
    match updates.recv().unwrap().content {
        Content::Preview(preview) => preview,
        _ => panic!("no preview"),
    }
}

#[test]
fn a_preview_holds_the_lines_around_the_hit() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("a");
    let text: String = (1..=1000).map(|number| format!("x{number}\n")).collect();
    fs::write(&path, text).unwrap();
    for (line_number, first, last) in [(1, 1, 151), (500, 350, 650), (1000, 850, 1000)] {
        let preview = preview(&path, line_number);
        let lines = preview.lines.unwrap();
        assert_eq!((preview.first_number, lines.len()), (first, last - first + 1));
        assert_eq!((lines[0][0].text.as_str(), lines[0][0].is_match), ("x", true));
        assert_eq!(lines[0][1].text, first.to_string());
    }
}

#[test]
fn a_file_that_vanished_has_no_preview() {
    assert!(preview(Path::new("/does/not/exist"), 1).lines.is_err());
}
