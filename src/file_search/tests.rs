use super::*;
use crate::context::Context;
use crate::matches::Selection;
use crate::pattern::{self, Options, Reach};
use crate::render::{Column, LineNumbers, Part};
use crate::stream::{self, Flow};

const TEXT: &str = "x1\n2\n3\nx4\n5\n6\n7\n8\nx9\nx10\n11\n\n13\nx14";

fn matcher(selection: Selection, line_limit: Option<usize>) -> Matcher {
    let regex = pattern::compile(&["x".to_owned()], Options::default()).unwrap();
    Matcher { regex, reach: Reach::SingleLine, selection, line_limit, replacement: None }
}

fn format(mode: Mode, before: usize, after: usize) -> Format<'static> {
    let style = Style {
        color: Color::Off,
        context: Context { before, after },
        part: Part::WholeLine,
        line_numbers: LineNumbers::Shown,
        column: Column::Hidden,
        line_limit: None,
    };
    Format { mode, style, links: false, headings: HeadingContext::Hidden, stats: None }
}

fn search_whole(matcher: &Matcher, format: Format<'_>) -> String {
    let mut output = Vec::new();
    let mut search = FileSearch::new(matcher, format, Path::new("f"));
    search.add_block(Block::whole(TEXT.as_bytes()), &mut output);
    search.finish(&mut output);
    String::from_utf8(output).unwrap()
}

/// Delivers the first bytes on their own, so that the blocks are cut at another place.
fn search_in_blocks(matcher: &Matcher, format: Format<'_>, first_bytes: usize) -> String {
    let (first, rest) = TEXT.as_bytes().split_at(first_bytes);
    let mut output = Vec::new();
    let mut search = FileSearch::new(matcher, format, Path::new("f"));
    stream::for_each_block(rest, first.to_vec(), format.style.context.before, |block| {
        search.add_block(block, &mut output);
        if search.is_finished() { Flow::Stop } else { Flow::Continue }
    })
    .unwrap();
    search.finish(&mut output);
    String::from_utf8(output).unwrap()
}

#[test]
fn blocks_give_the_same_output_as_the_whole_text() {
    for selection in [Selection::Matching, Selection::NotMatching] {
        for line_limit in [None, Some(0), Some(1), Some(3)] {
            let matcher = matcher(selection, line_limit);
            for (before, after) in [(0, 0), (1, 0), (0, 1), (2, 2), (9, 1), (1, 9)] {
                for mode in
                    [Mode::Lines, Mode::Json, Mode::Count, Mode::FileNames, Mode::FileNamesWithoutMatch]
                {
                    let format = format(mode, before, after);
                    let expected = search_whole(&matcher, format);
                    for first_bytes in 0..=TEXT.len() {
                        let found = search_in_blocks(&matcher, format, first_bytes);
                        assert_eq!(found, expected, "{selection:?} {line_limit:?} {format:?} {first_bytes}");
                    }
                }
            }
        }
    }
}
