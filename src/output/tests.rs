use super::*;

#[test]
fn separator_goes_only_between_files() {
    let mut written = Vec::new();
    let output = Output::new(&mut written, b"--\n");
    output.write_file(b"one\n").unwrap();
    output.write_file(b"two\n").unwrap();
    assert_eq!(written, b"one\n--\ntwo\n");
}

#[test]
fn write_errors_are_returned() {
    let mut too_small = [0_u8; 2];
    let output = Output::new(&mut too_small[..], b"");
    assert_eq!(output.write_file(b"long").unwrap_err().kind(), io::ErrorKind::WriteZero);
}
