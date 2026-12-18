use freya::prelude::*;

/// Returns the text of a field that shows `value` while the field with `focus` is not focused.
///
/// While the field is focused, the text is what the user typed.
pub fn use_shown_text(value: String, focus: AccessibilityId) -> State<String> {
    let mut text = use_state({
        let value = value.clone();
        move || value
    });
    let is_focused = use_focus(focus)().is_focused();
    use_side_effect_with_deps(&(value, is_focused), move |(value, is_focused)| {
        if !*is_focused {
            text.set_if_modified(value.clone());
        }
    });
    text
}
