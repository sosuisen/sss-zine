use crate::limits;

/// Returns whether `text` is a namespace: what an author writes to tell the own plugins from
/// the plugins of other authors.
#[must_use]
pub const fn is_namespace(text: &str) -> bool {
    !text.is_empty() && text.len() <= limits::NAMESPACE_BYTES
}
