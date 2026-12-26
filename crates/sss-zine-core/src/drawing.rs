use drawing_function_api::{
    Argument, Field, Localized, SvgSize, ValidationError, Value, is_namespace, localized_text,
};
use sss_zine_document::ObjectId;

/// A plugin that was in the folder of the drawing functions when the app started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingFunction {
    /// The place of the plugin, relative to the folder of the drawing functions, with `/`.
    pub plugin: String,
    /// The metadata of the plugin. [`None`] when it could not be read.
    pub metadata: Option<DrawingFunctionMetadata>,
}

/// The metadata of a plugin, for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingFunctionMetadata {
    /// The name of the drawing function in each language. It is not empty.
    pub name: Vec<Localized>,
    /// The description of the drawing function in each language. It can be empty.
    pub description: Vec<Localized>,
}

impl DrawingFunction {
    /// Returns the name in the menu, in the language `language`.
    ///
    /// It is the name in the metadata, picked by [`localized_text`]. Without metadata, it is
    /// the file name of the plugin without the extension `.wasm`, as
    /// [`without_plugin_extension`] gives it.
    #[must_use]
    pub fn menu_name(&self, language: &str) -> &str {
        match &self.metadata {
            Some(metadata) => localized_text(&metadata.name, language).unwrap_or_default(),
            None => without_plugin_extension(self.file_name()),
        }
    }

    /// Returns the file name of the plugin, without its folders.
    ///
    /// A drawing names its plugin by this name.
    #[must_use]
    pub fn file_name(&self) -> &str {
        self.plugin.rsplit('/').next().unwrap_or(&self.plugin)
    }

    /// Returns the file name of the plugin without its namespace and the `.` after it.
    ///
    /// It is [`None`] when the file name does not start with a namespace and a `.`, and when
    /// the rest is not a name without a `.` and then `.wasm`.
    #[must_use]
    pub fn file_name_without_namespace(&self) -> Option<&str> {
        let (namespace, rest) = self.file_name().split_once('.')?;
        let name = rest.strip_suffix(".wasm")?;
        (is_namespace(namespace) && !name.is_empty() && !name.contains('.')).then_some(rest)
    }

    /// Returns the description in the language `language`, picked by [`localized_text`].
    ///
    /// It is empty when the plugin has no description or no metadata.
    #[must_use]
    pub fn description(&self, language: &str) -> &str {
        self.metadata
            .as_ref()
            .and_then(|metadata| localized_text(&metadata.description, language))
            .unwrap_or_default()
    }
}

/// Returns the place of a plugin without the extension `.wasm`.
///
/// Only a lower-case `.wasm` at the end is removed. A place without that ending is returned as
/// it is. So is a place whose file name is only `.wasm`.
#[must_use]
pub fn without_plugin_extension(plugin: &str) -> &str {
    match plugin.strip_suffix(".wasm") {
        Some(stem) if !stem.is_empty() && !stem.ends_with('/') => stem,
        _ => plugin,
    }
}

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

/// What the drawing options panel shows for the selected drawing (ADR 012).
#[derive(Debug, Clone, PartialEq)]
pub enum DrawingPanel {
    /// The plugin was not in the folder of the drawing functions when the app started.
    Missing,
    /// The plugin cannot be used: `usage` failed.
    Unusable,
    /// The plugin has no way of drawing for the plugin version of the drawing.
    Incompatible,
    /// The inputs of the arguments.
    Fields(DrawingFields),
}

/// The inputs of the arguments of the selected drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingFields {
    /// The fields that `usage` returned, in the order of the inputs.
    pub fields: Vec<Field>,
    /// The values in the inputs, one for each field.
    pub values: Vec<Value>,
    /// Why a `draw` failed. A later `draw` that succeeds clears it only when the values are the
    /// arguments of the drawing. [`None`] when no `draw` failed.
    pub failure: Option<DrawFailure>,
}

/// Why a drawing was not added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddDrawingFailure {
    /// The plugin cannot be used: `usage` failed.
    Unusable,
    /// `draw` with the default values failed.
    Draw(DrawFailure),
}

#[derive(Debug, Clone)]
pub(crate) enum PendingCall {
    AddUsage {
        plugin: String,
        random: u32,
    },
    PanelUsage {
        id: ObjectId,
        random: u32,
    },
    PanelDraw {
        id: ObjectId,
        arguments: Vec<Argument>,
    },
    AddDraw(AddCall),
    AddFramedDraw {
        call: AddCall,
        frame: (u32, u32),
        svg: String,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct AddCall {
    pub(crate) plugin: String,
    pub(crate) plugin_version: u32,
    pub(crate) fields: Vec<Field>,
    pub(crate) arguments: Vec<Argument>,
}

pub(crate) fn input_values(fields: &[Field], arguments: &[Argument], random: u32) -> Vec<Value> {
    fields
        .iter()
        .map(|field| {
            arguments
                .iter()
                .find(|argument| argument.name == field.name)
                .map(|argument| &argument.value)
                .filter(|value| field.field_type.accepts(value))
                .cloned()
                .unwrap_or_else(|| field.field_type.default_value(random))
        })
        .collect()
}

pub(crate) fn arguments_of(fields: &[Field], values: &[Value]) -> Vec<Argument> {
    fields
        .iter()
        .zip(values)
        .map(|(field, value)| Argument {
            name: field.name.clone(),
            value: value.clone(),
        })
        .collect()
}
