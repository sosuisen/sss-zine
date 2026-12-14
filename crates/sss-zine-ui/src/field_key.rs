use freya::prelude::*;

use crate::is_quit_key;

pub(crate) fn field_key_down(event: Event<KeyboardEventData>) -> bool {
    if is_quit_key(&event) {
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
