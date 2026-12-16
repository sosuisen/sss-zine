use drawing_function_api::{Argument, Field, FieldType, Value};
use drawing_function_host::{DrawFailure, Host};

use crate::Failure;

const LOCATION: &str = "plugin.wasm";

/// What the checks of a plugin found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The name of the drawing function, from the metadata.
    pub name: String,
    /// The number of argument sets that `draw` was called with.
    pub sets: usize,
    /// The number of those sets that the drawing function answered with validation errors.
    pub refused: usize,
}

fn variants(field_type: &FieldType) -> Vec<Value> {
    match field_type {
        FieldType::Integer { min, max, .. } => vec![Value::Integer(*min), Value::Integer(*max)],
        FieldType::Float { min, max, .. } => vec![Value::Float(*min), Value::Float(*max)],
        FieldType::Choice { items, .. } => items
            .iter()
            .map(|item| Value::Choice(item.value.clone()))
            .collect(),
        FieldType::Color { .. } | FieldType::Seed { .. } => Vec::new(),
    }
}

/// Returns the argument sets that the draw check uses.
///
/// The first set has the default of every field. A seed without a default takes 0.
/// Each other set changes one argument: an integer and a float take their smallest and their
/// largest value, and a choice takes every item.
#[must_use]
pub fn argument_sets(fields: &[Field]) -> Vec<Vec<Argument>> {
    let defaults: Vec<Argument> = fields
        .iter()
        .map(|field| Argument {
            name: field.name.clone(),
            value: field.field_type.default_value(0),
        })
        .collect();
    let changed = fields.iter().enumerate().flat_map(|(index, field)| {
        let defaults = &defaults;
        variants(&field.field_type).into_iter().map(move |value| {
            let mut set = defaults.clone();
            set[index].value = value;
            set
        })
    });
    std::iter::once(defaults.clone()).chain(changed).collect()
}

/// Returns what the checks of a plugin file found in the host: the load, `usage`, and `draw`
/// with [`argument_sets`].
///
/// Validation errors are a failure only for the set of defaults.
///
/// # Errors
///
/// Returns the first check that the plugin does not pass.
///
/// # Panics
///
/// Panics when wasmtime cannot run on this machine.
pub fn check(plugin: &[u8]) -> Result<Checked, Failure> {
    let mut host = Host::new();
    let metadata = host.load(LOCATION, plugin).map_err(Failure::Load)?;
    let usage = host.usage(LOCATION, None).map_err(Failure::Usage)?;
    let sets = argument_sets(&usage.fields);
    let mut refused = 0;
    for (index, arguments) in sets.iter().enumerate() {
        match host.draw(LOCATION, usage.plugin_version, arguments, None) {
            Ok(_) => {}
            Err(DrawFailure::Invalid(_)) if index > 0 => refused += 1,
            Err(failure) => {
                return Err(Failure::Draw {
                    arguments: arguments.clone(),
                    failure,
                });
            }
        }
    }
    Ok(Checked {
        name: metadata.name,
        sets: sets.len(),
        refused,
    })
}
