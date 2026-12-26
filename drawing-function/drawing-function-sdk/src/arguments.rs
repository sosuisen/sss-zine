//! The definition of the arguments, and the reading of their values.

use drawing_function_api::{Argument, Field, Value};

use crate::{Color, Text};

/// The value of a seed field: the start of the random numbers of a drawing function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seed(pub u32);

/// The arguments of a drawing function, and what the app shows about the function.
pub trait Arguments: Sized {
    /// The namespace: what the author writes to tell the own plugins from those of others.
    ///
    /// It has 1 to 39 lower-case letters, digits and hyphens, and no hyphen at its start or
    /// its end. An author on GitHub writes the owner of the repository of the plugin.
    const NAMESPACE: &'static str;
    /// The name of the drawing function, for the person, in each language. It is not empty.
    const NAME: &'static [Text];
    /// The description of the drawing function in each language. It may be empty.
    const DESCRIPTION: &'static [Text];
    /// The plugin version: 1 or more.
    ///
    /// Raise it when the same arguments would give another drawing, and when the fields or
    /// the conditions of the validation errors change.
    const PLUGIN_VERSION: u32;

    /// Returns the fields, in the order of the inputs.
    fn fields() -> Vec<Field>;

    /// Returns the arguments that `values` hold, or `None` when `values` do not fit the fields.
    fn read(values: &[Argument]) -> Option<Self>;
}

fn value<'a>(values: &'a [Argument], name: &str) -> Option<&'a Value> {
    values
        .iter()
        .find(|argument| argument.name == name)
        .map(|argument| &argument.value)
}

/// Returns the value of the integer field with `name`.
#[must_use]
pub fn integer(values: &[Argument], name: &str) -> Option<i32> {
    match value(values, name)? {
        Value::Integer(value) => Some(*value),
        _ => None,
    }
}

/// Returns the value of the float field with `name`.
#[must_use]
pub fn float(values: &[Argument], name: &str) -> Option<f64> {
    match value(values, name)? {
        Value::Float(value) => Some(*value),
        _ => None,
    }
}

/// Returns the `value` of the chosen item of the choice field with `name`.
#[must_use]
pub fn choice<'a>(values: &'a [Argument], name: &str) -> Option<&'a str> {
    match value(values, name)? {
        Value::Choice(value) => Some(value),
        _ => None,
    }
}

/// Returns the value of the color field with `name`.
#[must_use]
pub fn color(values: &[Argument], name: &str) -> Option<Color> {
    match value(values, name)? {
        Value::Color(value) => Color::parse(value),
        _ => None,
    }
}

/// Returns the value of the seed field with `name`.
#[must_use]
pub fn seed(values: &[Argument], name: &str) -> Option<Seed> {
    match value(values, name)? {
        Value::Seed(value) => Some(Seed(*value)),
        _ => None,
    }
}
