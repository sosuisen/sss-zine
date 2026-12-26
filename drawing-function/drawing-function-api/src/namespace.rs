use crate::limits;

/// Returns whether `text` is a namespace: what an author writes to tell the own plugins from
/// the plugins of other authors.
///
/// A namespace has 1 to [`limits::NAMESPACE_BYTES`] characters. Each is an ASCII lower-case
/// letter, a digit or `-`. The first and the last are not `-`.
#[must_use]
pub const fn is_namespace(text: &str) -> bool {
    let text = text.as_bytes();
    if text.is_empty() || text.len() > limits::NAMESPACE_BYTES {
        return false;
    }
    if text[0] == b'-' || text[text.len() - 1] == b'-' {
        return false;
    }
    let mut at = 0;
    while at < text.len() {
        if !matches!(text[at], b'a'..=b'z' | b'0'..=b'9' | b'-') {
            return false;
        }
        at += 1;
    }
    true
}
