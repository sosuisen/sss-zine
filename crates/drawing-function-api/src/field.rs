/// One item of a choice field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceItem {
    /// The string that the host passes to `draw`.
    pub value: String,
    /// The text that the host shows to the person.
    pub label: String,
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
    /// A color as 8 hex digits: red, green, blue and opacity.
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
    /// The text that the host shows next to the input.
    pub label: String,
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
    /// The value of a color field: 8 hex digits.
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
    /// The text for the person.
    pub message: String,
}

/// What `usage` returned.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageInfo {
    /// The plugin version that the plugin used.
    pub plugin_version: u32,
    /// The fields, in the order of the inputs.
    pub fields: Vec<Field>,
}
