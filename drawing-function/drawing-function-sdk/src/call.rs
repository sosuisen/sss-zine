//! The two calls of the API, as plain Rust functions.
//!
//! A plugin file answers the host with them. A preview calls them directly.

use drawing_function_api::{Argument, UsageInfo, ValidationError};

use crate::{Arguments, Draw, Invalid};

/// Why `draw` gave no SVG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The drawing function does not draw for the plugin version.
    Incompatible,
    /// The drawing function did not accept the arguments.
    Invalid(Vec<ValidationError>),
}

/// Returns the fields of `T` for `plugin_version`. Without a version, it is the current one.
///
/// Returns `None` for a plugin version that is not the current one.
#[must_use]
pub fn usage<T: Arguments>(plugin_version: Option<u32>) -> Option<UsageInfo> {
    (plugin_version.unwrap_or(T::PLUGIN_VERSION) == T::PLUGIN_VERSION).then(|| UsageInfo {
        plugin_version: T::PLUGIN_VERSION,
        fields: T::fields(),
    })
}

/// Draws with `T` from `values`.
///
/// # Errors
///
/// Returns the reason when the plugin version is not the current one, when `values` do not
/// fit the fields, or when the drawing function did not accept the arguments.
pub fn draw<T: Arguments + Draw>(
    plugin_version: u32,
    values: &[Argument],
) -> Result<String, Refusal> {
    if plugin_version != T::PLUGIN_VERSION {
        return Err(Refusal::Incompatible);
    }
    T::read(values)
        .ok_or_else(|| Invalid::general("The arguments do not fit the fields."))
        .and_then(|arguments| arguments.draw())
        .map_err(|invalid| Refusal::Invalid(invalid.errors().to_vec()))
}
