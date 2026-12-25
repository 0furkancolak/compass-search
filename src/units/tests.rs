use super::*;

#[test]
fn units_are_applied() {
    assert_eq!(parse_size("10"), Ok(10));
    assert_eq!(parse_size("2K"), Ok(2048));
    assert_eq!(parse_size("1G"), Ok(1 << 30));
    assert_eq!(parse_duration("90s"), Ok(Duration::from_secs(90)));
    assert_eq!(parse_duration("2w"), Ok(Duration::from_secs(14 * 24 * 60 * 60)));
}

#[test]
fn anything_else_is_refused() {
    for text in ["", "K", "-1", "1.5K", "10x", "1 K", "+1", "ş", "1K1"] {
        assert!(parse_size(text).is_err(), "{text}");
    }
    assert!(parse_duration("5").is_err());
    assert_eq!(parse_size("18446744073709551615K"), Err("too large".to_owned()));
}
