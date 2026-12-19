//! The two calls of the API, as plain Rust functions.
//!
//! A plugin file answers the host with them. A preview calls them directly.

use drawing_function_api::{Argument, Field, Localized, UsageInfo, ValidationError};

const UNFIT: [(&str, &str); 2] = [
    ("en", "The value does not fit the field."),
    ("ja", "値が欄に合いません。"),
];
const NO_FIELD: [(&str, &str); 2] = [
    ("en", "An argument belongs to no field."),
    ("ja", "どの欄のものでもない引数があります。"),
];

fn texts(pairs: [(&str, &str); 2]) -> Vec<Localized> {
    pairs
        .iter()
        .map(|(language, text)| Localized::new(language, text))
        .collect()
}

use crate::{Arguments, Draw, Frame, Invalid, Message};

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

fn unfit(fields: &[Field], values: &[Argument]) -> Vec<ValidationError> {
    let fields_in_error = fields.iter().filter(|field| {
        let mut given = values.iter().filter(|argument| argument.name == field.name);
        !matches!(
            (given.next(), given.next()),
            (Some(argument), None) if field.field_type.accepts(&argument.value)
        )
    });
    let unknown = values
        .iter()
        .any(|argument| fields.iter().all(|field| field.name != argument.name));
    fields_in_error
        .map(|field| ValidationError {
            name: field.name.clone(),
            message: texts(UNFIT),
        })
        .chain(unknown.then(|| ValidationError {
            name: String::new(),
            message: texts(NO_FIELD),
        }))
        .collect()
}

/// Draws with `T` from `values`: with [`Draw::draw_in_frame`] when there is a `frame`, and
/// with [`Draw::draw`] when there is none.
///
/// The drawing function is only called with values that fit the fields: each field has
/// exactly one value, and the value follows the rules of the type of the field.
///
/// # Errors
///
/// Returns the reason when the plugin version is not the current one, when `values` do not
/// fit the fields, or when the drawing function did not accept the arguments.
pub fn draw<T: Arguments + Draw>(
    plugin_version: u32,
    values: &[Argument],
    frame: Option<Frame>,
) -> Result<String, Refusal> {
    if plugin_version != T::PLUGIN_VERSION {
        return Err(Refusal::Incompatible);
    }
    let errors = unfit(&T::fields(), values);
    if !errors.is_empty() {
        return Err(Refusal::Invalid(errors));
    }
    T::read(values)
        .ok_or_else(|| {
            Invalid::general(
                Message::new()
                    .en("The arguments cannot be read.")
                    .ja("引数を読めません。"),
            )
        })
        .and_then(|arguments| match frame {
            Some(frame) => arguments.draw_in_frame(frame),
            None => arguments.draw(),
        })
        .map_err(|invalid| Refusal::Invalid(invalid.errors().to_vec()))
}
