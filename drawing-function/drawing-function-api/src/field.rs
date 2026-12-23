use crate::Localized;

/// One item of a choice field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceItem {
    /// The string that the host passes to `draw`.
    pub value: String,
    /// The text that the host shows to the person, in each language.
    pub label: Vec<Localized>,
}

/// The type of a field, with its limits and its default value.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldType {
    /// A signed 32-bit integer from `min` to `max`.
    Integer {
        /// The smallest value.
        min: i32,
        /// The largest value.
        max: i32,
        /// The default value.
        default: i32,
    },
    /// A finite 64-bit float from `min` to `max`.
    Float {
        /// The smallest value.
        min: f64,
        /// The largest value.
        max: f64,
        /// The default value.
        default: f64,
    },
    /// One of the items.
    Choice {
        /// The items to choose from.
        items: Vec<ChoiceItem>,
        /// The `value` of the default item.
        default: String,
    },
    /// A color as 6 hex digits: red, green and blue.
    Color {
        /// The default color.
        default: String,
    },
    /// A seed of random numbers.
    Seed {
        /// The default seed. Without it, the host puts a random value.
        default: Option<u32>,
    },
}

/// The description of one argument of a drawing function.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The key of the argument.
    pub name: String,
    /// The text that the host shows next to the input, in each language.
    pub label: Vec<Localized>,
    /// The type of the argument.
    pub field_type: FieldType,
}

/// A value that the host passes to `draw`.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// The value of an integer field.
    Integer(i32),
    /// The value of a float field.
    Float(f64),
    /// The value of a choice field: the `value` of the chosen item.
    Choice(String),
    /// The value of a color field: 6 hex digits.
    Color(String),
    /// The value of a seed field.
    Seed(u32),
}

/// One argument of `draw`: the name of a field and its value.
#[derive(Debug, Clone, PartialEq)]
pub struct Argument {
    /// The name of the field.
    pub name: String,
    /// The value of the field.
    pub value: Value,
}

/// One error that `draw` returned for an argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// The name of the field. It is empty when the error belongs to no field.
    pub name: String,
    /// The text for the person, in each language.
    pub message: Vec<Localized>,
}

/// What `usage` returned.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageInfo {
    /// The plugin version that the plugin used.
    pub plugin_version: u32,
    /// The fields, in the order of the inputs.
    pub fields: Vec<Field>,
}

/// The part of a number field that a host shows as a slider, and the step of the slider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderSpan {
    /// The value at the left end.
    pub min: f64,
    /// The value at the right end.
    pub max: f64,
    /// The distance between two values next to each other.
    pub step: f64,
}

const SLIDER_CAP: f64 = 500.;

impl FieldType {
    /// Returns the span of the slider that a host shows beside a number field.
    ///
    /// The slider runs from the smallest value of the field to its largest value or 500,
    /// whichever is smaller.
    /// An integer moves by 1. A float moves by 1 when the slider is at least 10 wide,
    /// by 0.1 when it is at least 1 wide, and by 0.01 otherwise.
    /// Returns `None` for a field that is not a number, and for a number field whose smallest
    /// or largest value is not finite, whose smallest value is 500 or more, or whose smallest
    /// value is not below its largest value.
    #[must_use]
    pub fn slider_span(&self) -> Option<SliderSpan> {
        let (min, max, is_integer) = match *self {
            Self::Integer { min, max, .. } => (f64::from(min), f64::from(max), true),
            Self::Float { min, max, .. } => (min, max, false),
            Self::Choice { .. } | Self::Color { .. } | Self::Seed { .. } => return None,
        };
        if !(min.is_finite() && max.is_finite()) {
            return None;
        }
        let max = max.min(SLIDER_CAP);
        if min >= max {
            return None;
        }
        let step = match max - min {
            _ if is_integer => 1.,
            width if width >= 10. => 1.,
            width if width >= 1. => 0.1,
            _ => 0.01,
        };
        Some(SliderSpan { min, max, step })
    }

    /// Returns the smallest and the largest value of a number field as one text, such as `3 – 20`.
    ///
    /// A host shows this text beside the input.
    /// A float is written in the plain form when that takes at most 12 characters, and with an
    /// exponent otherwise.
    /// Returns `None` for a field that is not a number.
    #[must_use]
    pub fn range_text(&self) -> Option<String> {
        match self {
            Self::Integer { min, max, .. } => Some(format!("{min} – {max}")),
            Self::Float { min, max, .. } => {
                Some(format!("{} – {}", float_text(*min), float_text(*max)))
            }
            Self::Choice { .. } | Self::Color { .. } | Self::Seed { .. } => None,
        }
    }

    /// Returns the default value of the field, as the case of [`Value`] that belongs to the type.
    ///
    /// A seed without a default takes `random`.
    #[must_use]
    pub fn default_value(&self, random: u32) -> Value {
        match self {
            Self::Integer { default, .. } => Value::Integer(*default),
            Self::Float { default, .. } => Value::Float(*default),
            Self::Choice { default, .. } => Value::Choice(default.clone()),
            Self::Color { default } => Value::Color(default.clone()),
            Self::Seed { default } => Value::Seed(default.unwrap_or(random)),
        }
    }

    /// Returns whether `value` has the case of this type and fits the limits of the field.
    #[must_use]
    pub fn accepts(&self, value: &Value) -> bool {
        match (self, value) {
            (Self::Integer { min, max, .. }, Value::Integer(value)) => min <= value && value <= max,
            (Self::Float { min, max, .. }, Value::Float(value)) => {
                value.is_finite() && min <= value && value <= max
            }
            (Self::Choice { items, .. }, Value::Choice(value)) => {
                items.iter().any(|item| &item.value == value)
            }
            (Self::Color { .. }, Value::Color(value)) => {
                value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
            }
            (Self::Seed { .. }, Value::Seed(_)) => true,
            _ => false,
        }
    }
}

const PLAIN_FLOAT_LENGTH: usize = 12;

fn float_text(value: f64) -> String {
    let value = value + 0.0;
    let plain = value.to_string();
    if plain.len() <= PLAIN_FLOAT_LENGTH {
        plain
    } else {
        format!("{value:e}")
    }
}
