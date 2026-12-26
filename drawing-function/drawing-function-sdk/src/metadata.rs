//! The metadata of a plugin file, made when the plugin is compiled.

use drawing_function_api::{API_VERSION, is_namespace, limits};

use crate::Text;

const VERSION: [u8; 1] = {
    assert!(API_VERSION < 10);
    [b'0' + API_VERSION as u8]
};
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
const NAMESPACE: &[u8] = br#","namespace":""#;
const NAME: &[u8] = br#"","name":"#;
const DESCRIPTION: &[u8] = br#","description":"#;
const END: &[u8] = b"}";
const LANGUAGE: &[u8] = br#"{"language":""#;
const TEXT: &[u8] = br#"","text":""#;
const TEXT_END: &[u8] = br#""}"#;

const fn list_length(texts: &[Text]) -> usize {
    let mut length = 2;
    let mut at = 0;
    while at < texts.len() {
        if at > 0 {
            length += 1;
        }
        length += LANGUAGE.len()
            + escaped_length(texts[at].language)
            + TEXT.len()
            + escaped_length(texts[at].text)
            + TEXT_END.len();
        at += 1;
    }
    length
}

const fn put_list<const N: usize>(out: [u8; N], to: usize, texts: &[Text]) -> ([u8; N], usize) {
    let (mut out, mut to) = put(out, to, b"[");
    let mut at = 0;
    while at < texts.len() {
        if at > 0 {
            (out, to) = put(out, to, b",");
        }
        (out, to) = put(out, to, LANGUAGE);
        (out, to) = put_escaped(out, to, texts[at].language);
        (out, to) = put(out, to, TEXT);
        (out, to) = put_escaped(out, to, texts[at].text);
        (out, to) = put(out, to, TEXT_END);
        at += 1;
    }
    put(out, to, b"]")
}

/// Returns the length of the metadata in bytes.
#[must_use]
pub const fn length(namespace: &str, name: &[Text], description: &[Text]) -> usize {
    START.len()
        + VERSION.len()
        + NAMESPACE.len()
        + escaped_length(namespace)
        + NAME.len()
        + list_length(name)
        + DESCRIPTION.len()
        + list_length(description)
        + END.len()
}

/// Returns the metadata as JSON, at the start of an array. The rest of the array stays 0.
///
/// # Panics
///
/// Panics when `N` is smaller than [`length`] of the same namespace, name and description.
#[must_use]
pub const fn bytes<const N: usize>(
    namespace: &str,
    name: &[Text],
    description: &[Text],
) -> [u8; N] {
    let (out, to) = put([0; N], 0, START);
    let (out, to) = put(out, to, &VERSION);
    let (out, to) = put(out, to, NAMESPACE);
    let (out, to) = put_escaped(out, to, namespace);
    let (out, to) = put(out, to, NAME);
    let (out, to) = put_list(out, to, name);
    let (out, to) = put(out, to, DESCRIPTION);
    let (out, to) = put_list(out, to, description);
    put(out, to, END).0
}

const fn texts_fit(texts: &[Text]) -> bool {
    if texts.len() > limits::TEXTS {
        return false;
    }
    let mut at = 0;
    while at < texts.len() {
        let text = texts[at];
        if text.text.is_empty()
            || text.language.len() > limits::TEXT_BYTES
            || text.text.len() > limits::TEXT_BYTES
        {
            return false;
        }
        at += 1;
    }
    true
}

/// Stops when the namespace, the name, the description or the plugin version breaks a rule of
/// the API.
///
/// # Panics
///
/// Panics when the namespace is not one of the API, when the name has no text, when a text of
/// the name or the description is empty, when the name or the description has more texts than
/// the limit of the API, when a tag or a text is longer than the limit of the API, or when the
/// plugin version is 0.
pub const fn check(namespace: &str, name: &[Text], description: &[Text], plugin_version: u32) {
    assert!(
        is_namespace(namespace),
        "the namespace of a drawing function has 1 to 39 lower-case letters, digits and hyphens, and no hyphen at its start or its end"
    );
    assert!(
        !name.is_empty() && texts_fit(name),
        "the name of a drawing function has 1 to 16 texts, each not empty, of at most 1024 bytes"
    );
    assert!(
        texts_fit(description),
        "the description of a drawing function has at most 16 texts, each not empty, of at most 1024 bytes"
    );
    assert!(plugin_version >= 1, "the plugin version is 1 or more");
}
