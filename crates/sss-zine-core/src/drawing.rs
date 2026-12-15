use drawing_function_api::{Argument, Field, SvgSize, ValidationError};

/// Why the fields of a plugin did not come back from `usage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageFailure {
    /// The plugin cannot be used: its file, its metadata, its checks or the call failed.
    Unusable,
    /// The plugin has no way of drawing for the plugin version that was asked for.
    Incompatible,
}

/// What `draw` returned, after the host checked it.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    /// The SVG, as the plugin returned it.
    pub svg: String,
    /// The size that the root element of the SVG gives.
    pub size: SvgSize,
}

/// Why `draw` gave no SVG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawFailure {
    /// The plugin did not accept the arguments. The errors are for the person.
    Invalid(Vec<ValidationError>),
    /// The call failed: the plugin cannot be used, the call broke or went over a limit, or the
    /// SVG cannot be drawn.
    Failed,
}

#[derive(Debug, Clone)]
pub(crate) enum PendingCall {
    AddUsage {
        plugin: String,
        random: u32,
    },
    AddDraw {
        plugin: String,
        plugin_version: u32,
        arguments: Vec<Argument>,
    },
}

pub(crate) fn default_arguments(fields: &[Field], random: u32) -> Vec<Argument> {
    fields
        .iter()
        .map(|field| Argument {
            name: field.name.clone(),
            value: field.field_type.default_value(random),
        })
        .collect()
}
