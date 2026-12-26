use drawing_function_api::{Argument, Field, FieldType, FrameSize, Value, limits, localized_text};
use drawing_function_host::{DrawFailure, Host};

use crate::Failure;

const LOCATION: &str = "plugin.wasm";

/// What the checks of a plugin found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The namespace of the plugin, from the metadata.
    pub namespace: String,
    /// The plugin version that `usage` gave.
    pub plugin_version: u32,
    /// The English name of the drawing function, from the metadata.
    pub name: String,
    /// The number of argument sets that `draw` was called with.
    pub sets: usize,
    /// The number of those sets that the drawing function answered with validation errors.
    pub refused: usize,
    /// The number of frame sizes that `draw` was called with, with the defaults.
    pub frames: usize,
}

/// Returns the frame sizes that the draw check uses: each width and height is the smallest
/// or the largest of a frame.
#[must_use]
pub fn frame_sizes() -> Vec<FrameSize> {
    let (min, max) = (limits::FRAME_SIZE_MIN, limits::FRAME_SIZE_MAX);
    [(min, min), (max, min), (min, max), (max, max)]
        .into_iter()
        .filter_map(|(width, height)| FrameSize::new(width, height))
        .collect()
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

/// Returns what the checks of a plugin file found in the host: the load, `usage`, `draw`
/// without a frame with [`argument_sets`], and `draw` with the defaults in each of
/// [`frame_sizes`].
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
    let draw = |arguments: &Vec<Argument>, frame| {
        host.draw(LOCATION, usage.plugin_version, arguments, frame)
            .map_err(|failure| (arguments.clone(), frame, failure))
    };
    for (index, arguments) in sets.iter().enumerate() {
        match draw(arguments, None) {
            Ok(_) => {}
            Err((_, _, DrawFailure::Invalid(_))) if index > 0 => refused += 1,
            Err(failure) => return Err(failure.into()),
        }
    }
    let mut frames = 0;
    for frame in frame_sizes() {
        draw(&sets[0], Some(frame))?;
        frames += 1;
    }
    Ok(Checked {
        namespace: metadata.namespace,
        plugin_version: usage.plugin_version,
        name: localized_text(&metadata.name, "en")
            .unwrap_or_default()
            .to_owned(),
        sets: sets.len(),
        refused,
        frames,
    })
}
