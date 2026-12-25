use std::fs;
use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;
use ruzstd::encoding::{CompressionLevel, compress_to_vec};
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
    assert_eq!(
        read_text(file_with(&long).path(), Compressed::LeaveAsIs, &mut buffer).unwrap(),
        Some(&long[..])
    );
    assert_eq!(
        read_text(file_with(b"short").path(), Compressed::LeaveAsIs, &mut buffer).unwrap(),
        Some(&b"short"[..])
    );
    assert_eq!(read_text(file_with(b"").path(), Compressed::LeaveAsIs, &mut buffer).unwrap(), Some(&b""[..]));
}

#[test]
fn detects_a_nul_byte_before_and_after_the_probe() {
    let mut late = vec![b'a'; 2 * PROBE_BYTES as usize];
    late.push(0);
    for content in [&b"a\0b"[..], &late] {
        assert_eq!(
            read_text(file_with(content).path(), Compressed::LeaveAsIs, &mut Vec::new()).unwrap(),
            None
        );
    }
}

#[test]
fn drops_the_byte_order_mark() {
    let file = file_with(b"\xEF\xBB\xBFtext");
    assert_eq!(read_text(file.path(), Compressed::LeaveAsIs, &mut Vec::new()).unwrap(), Some(&b"text"[..]));
}

#[test]
fn refuses_an_oversized_file_without_reading_it() {
    let file = file_with(&[b'a'; PROBE_BYTES as usize]);
    // Extending leaves a hole, so no disk space is used.
    file.as_file().set_len(MAX_FILE_BYTES + 1).unwrap();
    let mut buffer = Vec::new();
    assert!(matches!(read_text(file.path(), Compressed::LeaveAsIs, &mut buffer), Err(ReadError::TooLarge)));
    assert!(buffer.capacity() < MAX_FILE_BYTES as usize);
}

#[test]
fn unpacking_stops_at_the_limit() {
    let text = [b'a'; 100_000];
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&text).unwrap();
    let packed = [
        (Format::Gzip, encoder.finish().unwrap()),
        (Format::Zstandard, compress_to_vec(&text[..], CompressionLevel::Fastest)),
    ];
    for (format, data) in packed {
        assert_eq!(Format::detect(&data), Some(format));
        let mut output = Vec::new();
        format.unpack(&data[..], 1000, &mut output).unwrap();
        // One byte more shows that the limit is exceeded.
        assert_eq!(output.len(), 1001, "{format:?}");
    }
}
