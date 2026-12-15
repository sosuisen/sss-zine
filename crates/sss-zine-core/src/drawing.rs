use drawing_function_api::{Argument, Field};

/// Why the fields of a plugin did not come back from `usage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageFailure {
    /// The plugin cannot be used: its file, its metadata, its checks or the call failed.
    Unusable,
    /// The plugin has no way of drawing for the plugin version that was asked for.
    Incompatible,
}

#[derive(Debug, Clone)]
pub(crate) enum PendingCall {
    AddUsage { plugin: String, random: u32 },
    AddDraw { plugin: String, plugin_version: u32 },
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
