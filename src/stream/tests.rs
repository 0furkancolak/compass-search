use super::*;

/// Hands out a few bytes at a time, as a slow pipe does.
struct Slow<'a> {
    text: &'a [u8],
    step: usize,
}

impl Read for Slow<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let step = self.step;
        (&mut self.text).take(step as u64).read(buffer)
    }
}

/// The new text of each block, and how many earlier lines came with it.
fn blocks(text: &[u8], step: usize, lines_before: usize) -> (Vec<(String, usize)>, End) {
    let mut blocks = Vec::new();
    let end = for_each_block(Slow { text, step }, Vec::new(), lines_before, |block| {
        let (old, new) = block.haystack.split_at(block.searched);
        blocks.push((String::from_utf8(new.to_vec()).unwrap(), old.lines_count()));
        Flow::Continue
    });
    (blocks, end.unwrap())
}

trait LinesCount {
    fn lines_count(&self) -> usize;
}

impl LinesCount for [u8] {
    fn lines_count(&self) -> usize {
        memchr_iter(b'\n', self).count()
    }
}

#[test]
fn blocks_consist_of_whole_lines_and_earlier_context() {
    let (found, end) = blocks(b"a\nbb\nccc\ndd", 2, 1);
    let expected = [("a\n", 0), ("bb\n", 1), ("ccc\n", 1), ("dd", 1)];
    assert_eq!(found, expected.map(|(text, before)| (text.to_owned(), before)));
    assert_eq!(end, End::Complete);
}

#[test]
fn every_byte_is_searched_once() {
    let text = b"one\n\ntwo\nthree\n\n\nfour";
    for step in 1..text.len() + 2 {
        for lines_before in 0..4 {
            let (found, _) = blocks(text, step, lines_before);
            let joined: String = found.into_iter().map(|(text, _)| text).collect();
            assert_eq!(joined.as_bytes(), text, "{step} {lines_before}");
        }
    }
}

#[test]
fn binary_data_ends_the_text() {
    assert_eq!(
        blocks(b"a\nb\n\0c\nd\n", 2, 0),
        (vec![("a\n".to_owned(), 0), ("b\n".to_owned(), 0)], End::Binary)
    );
}
