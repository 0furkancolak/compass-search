//! Files that are not plain UTF-8 text.

use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;
use ruzstd::encoding::{CompressionLevel, compress_to_vec};

use crate::support::Workspace;

const TEXT: &str = "one\nneedle\n";

fn gzip(text: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text).unwrap();
    encoder.finish().unwrap()
}

fn zstd(text: &[u8]) -> Vec<u8> {
    compress_to_vec(text, CompressionLevel::Fastest)
}

fn utf16(text: &str, to_bytes: fn(u16) -> [u8; 2]) -> Vec<u8> {
    text.encode_utf16().flat_map(to_bytes).collect()
}

#[test]
fn utf16_with_a_byte_order_mark_is_decoded() {
    let workspace = Workspace::new(&[]);
    workspace.write("big", &utf16("\u{feff}ş😀 needle\r\n", u16::to_be_bytes));
    workspace.write("little", &utf16("\u{feff}ş😀 needle", u16::to_le_bytes));
    assert_eq!(
        workspace.search(&["--sort=path", r"^ş. needle"]).text(),
        "big:1:ş😀 needle\r\nlittle:1:ş😀 needle\n"
    );
}

#[test]
fn damaged_utf16_does_not_stop_the_search() {
    let workspace = Workspace::new(&[]);
    // A lone surrogate and half a character at the end.
    workspace.write("a", b"\xff\xfe\x00\xd8x\x00\n\x00y\x00z");
    assert_eq!(workspace.search(&["x|y"]).text(), "a:1:\u{fffd}x\na:2:y\u{fffd}\n");
}

#[test]
fn compressed_files_are_searched_on_request() {
    let workspace = Workspace::new(&[("plain", TEXT)]);
    workspace.write("gz", &gzip(TEXT.as_bytes()));
    workspace.write("zst", &zstd(TEXT.as_bytes()));
    // Both formats allow several compressed parts in one file.
    workspace.write("gz2", &[gzip(b"one\n"), gzip(b"needle")].concat());
    workspace.write("zst2", &[zstd(b"one\n"), zstd(b"needle")].concat());
    workspace.write("binary", &gzip(b"needle\0"));

    assert_eq!(workspace.search(&["needle"]).text(), "plain:2:needle\n");
    let names = ["gz2", "gz", "plain", "zst2", "zst"];
    let expected = names.map(|name| format!("{name}:2:needle"));
    assert_eq!(workspace.search(&["-z", "needle"]).sorted_lines(), expected);
    assert_eq!(workspace.search_input(&["-z", "needle", "-"], &gzip(b"needle")).text(), "<stdin>:1:needle\n");
}

#[test]
fn damaged_compressed_files_are_reported() {
    let workspace = Workspace::new(&[("plain", TEXT)]);
    for (name, data) in [("gz", gzip(TEXT.as_bytes())), ("zst", zstd(&b"needle\n".repeat(100)))] {
        workspace.write(name, &data[..data.len() / 2]);
        let result = workspace.search(&["-z", "needle", name, "plain"]);
        assert_eq!((result.code, result.text().as_str()), (Some(2), "plain:2:needle\n"), "{name}");
        assert!(result.stderr.contains(name), "{result:?}");
    }
}
