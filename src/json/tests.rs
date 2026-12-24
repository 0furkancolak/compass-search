use super::*;

#[test]
fn base64_matches_the_examples_of_rfc_4648() {
    let examples = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];
    for (plain, encoded) in examples {
        assert_eq!(base64(plain.as_bytes()), encoded);
    }
    assert_eq!(base64(b"\xfb\xff\xfe"), "+//+");
}

#[test]
fn control_characters_and_quotes_are_escaped() {
    assert_eq!(quoted("a\"\\\n\r\t\x01\x1fé"), r#""a\"\\\n\r\t\u0001\u001fé""#);
}
