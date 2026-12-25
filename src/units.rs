//! Reads sizes and durations such as `10M` and `2d`.

use std::time::Duration;

#[cfg(test)]
mod tests;

const KIB: u64 = 1024;
const SIZE_UNITS: &[(&str, u64)] = &[("", 1), ("K", KIB), ("M", KIB * KIB), ("G", KIB * KIB * KIB)];

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const DURATION_UNITS: &[(&str, u64)] = &[("s", 1), ("m", MINUTE), ("h", HOUR), ("d", DAY), ("w", 7 * DAY)];

pub fn parse_size(text: &str) -> Result<u64, String> {
    parse(text, SIZE_UNITS, "a number of bytes, optionally followed by K, M or G")
}

pub fn parse_duration(text: &str) -> Result<Duration, String> {
    parse(text, DURATION_UNITS, "a number followed by s, m, h, d or w").map(Duration::from_secs)
}

fn parse(text: &str, units: &[(&str, u64)], expected: &str) -> Result<u64, String> {
    let digits = text.trim_end_matches(|character: char| !character.is_ascii_digit());
    let unit = &text[digits.len()..];
    let factor = units.iter().find(|(name, _)| *name == unit).map(|(_, factor)| factor);
    let is_number = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
    let (Some(factor), true) = (factor, is_number) else {
        return Err(format!("expected {expected}"));
    };
    let number: Option<u64> = digits.parse().ok();
    number.and_then(|number| number.checked_mul(*factor)).ok_or_else(|| "too large".to_owned())
}
