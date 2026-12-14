use freya::prelude::*;

use crate::text_editor::SHORTCUT_LETTERS;

pub(crate) fn field_key_down(event: Event<KeyboardEventData>) -> bool {
    if is_meta_letter_for_the_app(&event) {
        return false;
    }
    match &event.key {
        Key::Named(NamedKey::Enter | NamedKey::Escape | NamedKey::Shift) => true,
        _ => {
            event.stop_propagation();
            event.prevent_default();
            true
        }
    }
}

fn is_meta_letter_for_the_app(event: &KeyboardEventData) -> bool {
    event.modifiers.meta()
        && matches!(&event.key, Key::Character(letter)
            if !SHORTCUT_LETTERS.contains(&letter.to_lowercase().as_str()))
}
