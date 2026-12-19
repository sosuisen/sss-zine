use std::collections::HashSet;

use crate::Localized;
use crate::field::{ChoiceItem, Field, FieldType, UsageInfo};
use crate::limits;

/// Why a host does not use what `usage` returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageProblem {
    /// The plugin version is 0, or it is not the requested one.
    PluginVersion,
    /// A field name is empty, or two fields have the same name.
    FieldName,
    /// A field label has no text, or an empty text.
    FieldLabel,
    /// A minimum is above its maximum.
    Range,
    /// A float limit or a float default is not finite.
    NotFinite,
    /// A choice has no item, or an item has an empty or repeated value, or a label without a
    /// text or with an empty text.
    ChoiceItems,
    /// A default value does not fit its own field.
    Default,
    /// A count or a length is over a limit of the API.
    Limit,
}

/// Checks what `usage` returned.
///
/// `requested` is the plugin version that the host passed to `usage`.
///
/// # Errors
///
/// Returns the first rule that the usage breaks.
pub fn check_usage(usage: &UsageInfo, requested: Option<u32>) -> Result<(), UsageProblem> {
    if usage.plugin_version == 0 || requested.is_some_and(|version| version != usage.plugin_version)
    {
        return Err(UsageProblem::PluginVersion);
    }
    if usage.fields.len() > limits::FIELDS {
        return Err(UsageProblem::Limit);
    }
    let mut names = HashSet::new();
    for field in &usage.fields {
        check_field(field)?;
        if !names.insert(field.name.as_str()) {
            return Err(UsageProblem::FieldName);
        }
    }
    Ok(())
}

fn check_field(field: &Field) -> Result<(), UsageProblem> {
    if too_long(&field.name) || label_too_long(&field.label) {
        return Err(UsageProblem::Limit);
    }
    if field.name.is_empty() {
        return Err(UsageProblem::FieldName);
    }
    if label_empty(&field.label) {
        return Err(UsageProblem::FieldLabel);
    }
    match &field.field_type {
        FieldType::Integer { min, max, .. } if min > max => return Err(UsageProblem::Range),
        FieldType::Float { min, max, default }
            if !(min.is_finite() && max.is_finite() && default.is_finite()) =>
        {
            return Err(UsageProblem::NotFinite);
        }
        FieldType::Float { min, max, .. } if min > max => return Err(UsageProblem::Range),
        FieldType::Choice { items, .. } => check_items(items)?,
        _ => {}
    }
    if field.field_type.accepts(&field.field_type.default_value(0)) {
        Ok(())
    } else {
        Err(UsageProblem::Default)
    }
}

fn check_items(items: &[ChoiceItem]) -> Result<(), UsageProblem> {
    if items.len() > limits::CHOICE_ITEMS {
        return Err(UsageProblem::Limit);
    }
    if items.is_empty() {
        return Err(UsageProblem::ChoiceItems);
    }
    let mut values = HashSet::new();
    for item in items {
        if too_long(&item.value) || label_too_long(&item.label) {
            return Err(UsageProblem::Limit);
        }
        if item.value.is_empty() || label_empty(&item.label) || !values.insert(item.value.as_str())
        {
            return Err(UsageProblem::ChoiceItems);
        }
    }
    Ok(())
}

fn label_too_long(label: &[Localized]) -> bool {
    label.len() > limits::TEXTS
        || label
            .iter()
            .any(|text| too_long(&text.language) || too_long(&text.text))
}

fn label_empty(label: &[Localized]) -> bool {
    label.is_empty() || label.iter().any(|text| text.text.is_empty())
}

fn too_long(text: &str) -> bool {
    text.len() > limits::TEXT_BYTES
}
