//! Decodes UTF-16, which is recognised by its byte order mark.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Utf16 {
    LittleEndian,
    BigEndian,
}

pub const LITTLE_ENDIAN_MARK: &[u8] = b"\xFF\xFE";
pub const BIG_ENDIAN_MARK: &[u8] = b"\xFE\xFF";

impl Utf16 {
    pub fn detect(data: &[u8]) -> Option<Self> {
        if data.starts_with(LITTLE_ENDIAN_MARK) {
            Some(Self::LittleEndian)
        } else if data.starts_with(BIG_ENDIAN_MARK) {
            Some(Self::BigEndian)
        } else {
            None
        }
    }

    /// Decodes the text after the byte order mark. Invalid parts become U+FFFD.
    pub fn decode(self, data: &[u8]) -> String {
        let (pairs, rest) = data[LITTLE_ENDIAN_MARK.len()..].as_chunks();
        let units = pairs.iter().map(|&pair| match self {
            Self::LittleEndian => u16::from_le_bytes(pair),
            Self::BigEndian => u16::from_be_bytes(pair),
        });
        let mut text = String::with_capacity(data.len());
        text.extend(char::decode_utf16(units).map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER)));
        if !rest.is_empty() {
            text.push(char::REPLACEMENT_CHARACTER);
        }
        text
    }
}
