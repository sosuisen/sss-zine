use freya::prelude::*;

use crate::{is_quit_key, text_editor::SHORTCUT_LETTERS};

pub(crate) fn field_key_down(event: Event<KeyboardEventData>) -> bool {
    if is_quit_key(&event) || is_meta_letter_for_the_app(&event) {
        return false;
    }
    match &event.key {
        Key::Named(NamedKey::Enter | NamedKey::Escape | NamedKey::Shift) => true,
        Key::Named(NamedKey::Tab) => false,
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
