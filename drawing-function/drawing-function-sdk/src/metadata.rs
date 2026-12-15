//! The metadata of a plugin file, made when the plugin is compiled.

const API_VERSION: &str = "1";
const HEX: &[u8; 16] = b"0123456789abcdef";

const fn escaped_length(text: &str) -> usize {
    let text = text.as_bytes();
    let mut length = 0;
    let mut at = 0;
    while at < text.len() {
        length += match text[at] {
            b'"' | b'\\' => 2,
            0..0x20 => 6,
            _ => 1,
        };
        at += 1;
    }
    length
}

const fn put<const N: usize>(mut out: [u8; N], mut to: usize, bytes: &[u8]) -> ([u8; N], usize) {
    let mut at = 0;
    while at < bytes.len() {
        out[to] = bytes[at];
        to += 1;
        at += 1;
    }
    (out, to)
}

const fn put_escaped<const N: usize>(
    mut out: [u8; N],
    mut to: usize,
    text: &str,
) -> ([u8; N], usize) {
    let text = text.as_bytes();
    let mut at = 0;
    while at < text.len() {
        let byte = text[at];
        (out, to) = match byte {
            b'"' | b'\\' => put(out, to, &[b'\\', byte]),
            0..0x20 => put(
                out,
                to,
                &[
                    b'\\',
                    b'u',
                    b'0',
                    b'0',
                    HEX[(byte >> 4) as usize],
                    HEX[(byte & 0xf) as usize],
                ],
            ),
            _ => put(out, to, &[byte]),
        };
        at += 1;
    }
    (out, to)
}

const START: &[u8] = br#"{"api_version":"#;
const NAME: &[u8] = br#","name":""#;
const DESCRIPTION: &[u8] = br#"","description":""#;
const END: &[u8] = br#""}"#;

/// Returns the length of the metadata in bytes.
#[must_use]
pub const fn length(name: &str, description: &str) -> usize {
    START.len()
        + API_VERSION.len()
        + NAME.len()
        + escaped_length(name)
        + DESCRIPTION.len()
        + escaped_length(description)
        + END.len()
}

/// Returns the metadata as JSON, at the start of an array. The rest of the array stays 0.
///
/// # Panics
///
/// Panics when `N` is smaller than [`length`] of the same name and description.
#[must_use]
pub const fn bytes<const N: usize>(name: &str, description: &str) -> [u8; N] {
    let (out, to) = put([0; N], 0, START);
    let (out, to) = put(out, to, API_VERSION.as_bytes());
    let (out, to) = put(out, to, NAME);
    let (out, to) = put_escaped(out, to, name);
    let (out, to) = put(out, to, DESCRIPTION);
    let (out, to) = put_escaped(out, to, description);
    put(out, to, END).0
}
