//! The glue between the WIT and the plain Rust calls. It is only built for a plugin file.

pub use wit_bindgen;

use crate::call::{self, Refusal};
use crate::{Arguments, Draw};

wit_bindgen::generate!({
    world: "drawing-function",
    path: "../drawing-function-api/wit",
    pub_export_macro: true,
    export_macro_name: "export_guest",
    default_bindings_module: "drawing_function_sdk::wasm",
    runtime_path: "drawing_function_sdk::wasm::wit_bindgen::rt",
});

/// The types of the standard library, for the code that `export!` writes.
pub mod __rt {
    pub use std::string::String;
    pub use std::vec::Vec;
}

fn localized(texts: Vec<drawing_function_api::Localized>) -> Vec<Localized> {
    texts
        .into_iter()
        .map(|text| Localized {
            language: text.language,
            text: text.text,
        })
        .collect()
}

fn field_type(field_type: drawing_function_api::FieldType) -> FieldType {
    use drawing_function_api::FieldType as Api;
    match field_type {
        Api::Integer { min, max, default } => FieldType::Integer(IntegerSpec { min, max, default }),
        Api::Float { min, max, default } => FieldType::Float(FloatSpec { min, max, default }),
        Api::Choice { items, default } => FieldType::Choice(ChoiceSpec {
            items: items
                .into_iter()
                .map(|item| ChoiceItem {
                    value: item.value,
                    label: localized(item.label),
                })
                .collect(),
            default,
        }),
        Api::Color { default } => FieldType::Color(ColorSpec { default }),
        Api::Seed { default } => FieldType::Seed(SeedSpec { default }),
    }
}

fn value(value: &Value) -> drawing_function_api::Value {
    use drawing_function_api::Value as Api;
    match value {
        Value::Integer(value) => Api::Integer(*value),
        Value::Float(value) => Api::Float(*value),
        Value::Choice(value) => Api::Choice(value.clone()),
        Value::Color(value) => Api::Color(value.clone()),
        Value::Seed(value) => Api::Seed(*value),
    }
}

/// Answers the `usage` of the WIT with `T`.
pub fn usage<T: Arguments>(plugin_version: Option<u32>) -> Result<UsageInfo, UsageError> {
    let usage = call::usage::<T>(plugin_version).ok_or(UsageError::IncompatiblePluginVersion)?;
    Ok(UsageInfo {
        plugin_version: usage.plugin_version,
        fields: usage
            .fields
            .into_iter()
            .map(|field| Field {
                name: field.name,
                label: localized(field.label),
                type_: field_type(field.field_type),
            })
            .collect(),
    })
}

/// Answers the `draw` of the WIT with `T`.
pub fn draw<T: Arguments + Draw>(
    plugin_version: u32,
    arguments: &[Argument],
    frame: Option<FrameSize>,
) -> Result<String, DrawError> {
    let arguments: Vec<_> = arguments
        .iter()
        .map(|argument| drawing_function_api::Argument {
            name: argument.name.clone(),
            value: value(&argument.value),
        })
        .collect();
    let frame = match frame {
        Some(FrameSize { width, height }) => {
            Some(crate::Frame::new(width, height).ok_or_else(|| {
                DrawError::Invalid(vec![ValidationError {
                    name: String::new(),
                    message: vec![
                        Localized {
                            language: "en".to_string(),
                            text: "The size of the frame is outside the range of the API."
                                .to_string(),
                        },
                        Localized {
                            language: "ja".to_string(),
                            text: "枠の大きさが、APIの範囲の外です。".to_string(),
                        },
                    ],
                }])
            })?)
        }
        None => None,
    };
    call::draw::<T>(plugin_version, &arguments, frame).map_err(|refusal| match refusal {
        Refusal::Incompatible => DrawError::IncompatiblePluginVersion,
        Refusal::Invalid(errors) => DrawError::Invalid(
            errors
                .into_iter()
                .map(|error| ValidationError {
                    name: error.name,
                    message: localized(error.message),
                })
                .collect(),
        ),
    })
}
