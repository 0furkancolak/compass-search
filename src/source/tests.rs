use std::fs;

use tempfile::NamedTempFile;

use super::*;

fn file_with(content: &[u8]) -> NamedTempFile {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), content).unwrap();
    file
}

#[test]
fn reads_text_and_forgets_the_previous_file() {
    let mut buffer = b"left over".to_vec();
    let long = vec![b'a'; 3 * PROBE_BYTES as usize];
    assert_eq!(read_text(file_with(&long).path(), &mut buffer).unwrap(), Some(&long[..]));
    assert_eq!(read_text(file_with(b"short").path(), &mut buffer).unwrap(), Some(&b"short"[..]));
    assert_eq!(read_text(file_with(b"").path(), &mut buffer).unwrap(), Some(&b""[..]));
}

#[test]
fn detects_a_nul_byte_before_and_after_the_probe() {
    let mut late = vec![b'a'; 2 * PROBE_BYTES as usize];
    late.push(0);
    for content in [&b"a\0b"[..], &late] {
        assert_eq!(read_text(file_with(content).path(), &mut Vec::new()).unwrap(), None);
    }
}

#[test]
fn drops_the_byte_order_mark() {
    let file = file_with(b"\xEF\xBB\xBFtext");
    assert_eq!(read_text(file.path(), &mut Vec::new()).unwrap(), Some(&b"text"[..]));
}

#[test]
fn refuses_an_oversized_file_without_reading_it() {
    let file = file_with(&[b'a'; PROBE_BYTES as usize]);
    // Extending leaves a hole, so no disk space is used.
    file.as_file().set_len(MAX_FILE_BYTES + 1).unwrap();
    let mut buffer = Vec::new();
    assert!(matches!(read_text(file.path(), &mut buffer), Err(ReadError::TooLarge)));
    assert!(buffer.capacity() < MAX_FILE_BYTES as usize);
}
