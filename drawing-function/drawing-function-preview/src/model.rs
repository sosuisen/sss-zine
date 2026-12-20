//! What the preview works out without a window.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
};

use drawing_function_api::{
    Argument, Field, FieldType, FrameSize, Localized, SvgProblem, SvgSize, UsageInfo, UsageProblem,
    ValidationError, Value, check_svg, check_usage, limits,
};
use drawing_function_sdk::{
    Arguments, Draw,
    call::{self, Refusal},
};

/// What one draw of the preview gave.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The SVG, which the host accepts.
    Picture {
        /// The SVG that the drawing function returned.
        svg: String,
        /// The size that the root of the SVG gives.
        size: SvgSize,
    },
    /// The names of the fields whose text is no value of the field. Nothing was drawn.
    Unread(Vec<String>),
    /// The validation errors that the drawing function returned.
    Invalid(Vec<ValidationError>),
    /// The drawing function returned validation errors that the host refuses.
    Errors,
    /// The drawing function returned an SVG that the host refuses.
    Svg(SvgProblem),
    /// The drawing function panicked, with this message.
    Panic(String),
}

/// Where the export of the plugin file stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Export {
    /// No export has run yet.
    Idle,
    /// The build runs.
    Building,
    /// The plugin file was copied to this path.
    Done(PathBuf),
    /// The export failed, for this reason.
    Failed(String),
}

impl From<Result<PathBuf, String>> for Export {
    fn from(result: Result<PathBuf, String>) -> Self {
        match result {
            Ok(file) => Self::Done(file),
            Err(reason) => Self::Failed(reason),
        }
    }
}

/// A drawing function, as the preview sees it.
#[derive(Debug, Clone)]
pub struct Plugin {
    /// The display name in each language.
    pub name: Vec<Localized>,
    /// The description in each language. It may be empty.
    pub description: Vec<Localized>,
    /// The fields, in the order of the definition.
    pub fields: Vec<Field>,
    /// The rule of the API that the fields break, if any.
    pub problem: Option<UsageProblem>,
    draw: fn(&[Argument], Option<FrameSize>) -> Outcome,
}

impl Plugin {
    /// Returns the drawing function `T`, as the preview sees it.
    #[must_use]
    pub fn of<T: Arguments + Draw>() -> Self {
        let usage = UsageInfo {
            plugin_version: T::PLUGIN_VERSION,
            fields: T::fields(),
        };
        Self {
            name: T::NAME.iter().copied().map(Into::into).collect(),
            description: T::DESCRIPTION.iter().copied().map(Into::into).collect(),
            problem: check_usage(&usage, None).err(),
            fields: usage.fields,
            draw: draw::<T>,
        }
    }

    /// Returns the first text of the entry of each field: its default, and 0 for a seed
    /// without a default.
    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        self.fields
            .iter()
            .map(|field| text_of(&field.field_type.default_value(0)))
            .collect()
    }

    /// Returns what the drawing function gives for the texts of the entries, in a frame of
    /// the size `frame` if there is one.
    ///
    /// `texts` has one text for each field, in the order of the fields.
    #[must_use]
    pub fn draw(&self, texts: &[String], frame: Option<FrameSize>) -> Outcome {
        let read = self.fields.iter().zip(texts).map(|(field, text)| {
            value_of(&field.field_type, text)
                .map(|value| Argument {
                    name: field.name.clone(),
                    value,
                })
                .ok_or_else(|| field.name.clone())
        });
        let (arguments, unread): (Vec<_>, Vec<_>) = read.partition(Result::is_ok);
        if unread.is_empty() {
            let arguments: Vec<Argument> = arguments.into_iter().flatten().collect();
            (self.draw)(&arguments, frame)
        } else {
            Outcome::Unread(unread.into_iter().filter_map(Result::err).collect())
        }
    }
}

/// Returns the text that an entry shows for `value`.
#[must_use]
pub fn text_of(value: &Value) -> String {
    match value {
        Value::Integer(value) => value.to_string(),
        Value::Float(value) => value.to_string(),
        Value::Choice(value) | Value::Color(value) => value.clone(),
        Value::Seed(value) => value.to_string(),
    }
}

/// Returns the value of a field for the text of its entry, or `None` when the text is no
/// value of the field.
#[must_use]
pub fn value_of(field_type: &FieldType, text: &str) -> Option<Value> {
    let number = text.trim();
    let value = match field_type {
        FieldType::Integer { .. } => Value::Integer(number.parse().ok()?),
        FieldType::Float { .. } => Value::Float(number.parse().ok()?),
        FieldType::Choice { .. } => Value::Choice(text.to_string()),
        FieldType::Color { .. } => Value::Color(text.to_string()),
        FieldType::Seed { .. } => Value::Seed(number.parse().ok()?),
    };
    field_type.accepts(&value).then_some(value)
}

/// Returns whether the host takes these validation errors.
///
/// The host refuses an empty list, more errors than [`limits::FIELDS`], a message in more
/// languages than [`limits::TEXTS`], and a name, a language tag or a text longer than
/// [`limits::TEXT_BYTES`].
#[must_use]
pub fn host_takes(errors: &[ValidationError]) -> bool {
    let fits = |text: &str| text.len() <= limits::TEXT_BYTES;
    !errors.is_empty()
        && errors.len() <= limits::FIELDS
        && errors.iter().all(|error| {
            fits(&error.name)
                && error.message.len() <= limits::TEXTS
                && error
                    .message
                    .iter()
                    .all(|text| fits(&text.language) && fits(&text.text))
        })
}

/// Returns whether `subfolder` can be the export destination.
///
/// It names a subfolder under the plugin folder, with `/` between the names. An empty text
/// is the plugin folder itself. A text that starts with `/` or `-`, or that holds `..`, `\`
/// or `:`, is refused.
#[must_use]
pub fn accepts_destination(subfolder: &str) -> bool {
    !subfolder.starts_with(['/', '-'])
        && !subfolder.contains("..")
        && !subfolder.contains(['\\', ':'])
}

/// Returns the folder of the export destination `subfolder` under `plugin_folder`.
#[must_use]
pub fn destination_folder(plugin_folder: &Path, subfolder: &str) -> PathBuf {
    subfolder
        .split('/')
        .filter(|name| !name.is_empty())
        .fold(plugin_folder.to_path_buf(), |folder, name| {
            folder.join(name)
        })
}

/// Returns the last `count` lines of `text`, without the blank lines around the text.
#[must_use]
pub fn last_lines(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.trim().lines().collect();
    lines[lines.len().saturating_sub(count)..].join("\n")
}

fn draw<T: Arguments + Draw>(arguments: &[Argument], frame: Option<FrameSize>) -> Outcome {
    let drawn = catch_unwind(AssertUnwindSafe(|| {
        call::draw::<T>(T::PLUGIN_VERSION, arguments, frame)
    }));
    match drawn {
        Ok(Ok(svg)) => match check_svg(&svg) {
            Ok(checked) => Outcome::Picture {
                svg,
                size: checked.size,
            },
            Err(problem) => Outcome::Svg(problem),
        },
        Ok(Err(Refusal::Invalid(errors))) if host_takes(&errors) => Outcome::Invalid(errors),
        Ok(Err(_)) => Outcome::Errors,
        Err(panic) => Outcome::Panic(
            panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_string()))
                .unwrap_or_default(),
        ),
    }
}
