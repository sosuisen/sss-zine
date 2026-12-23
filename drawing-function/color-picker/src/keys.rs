use freya::prelude::*;

const SHORTCUT_LETTERS: [&str; 6] = ["a", "c", "x", "v", "z", "y"];

/// Returns whether the key is the save key: Ctrl+S, or Cmd+S on macOS, without Shift.
#[must_use]
pub fn is_save_key(event: &KeyboardEventData) -> bool {
    event.modifiers.contains(Modifiers::ctrl_or_meta())
        && !event.modifiers.shift()
        && matches!(&event.key, Key::Character(letter) if letter.eq_ignore_ascii_case("s"))
}

/// Returns the letter of an undo or redo key: Z or Y with Ctrl, or with Cmd on macOS.
///
/// The letter is in lowercase. The key may have Shift too.
#[must_use]
pub fn history_letter(event: &KeyboardEventData) -> Option<char> {
    let Key::Character(letter) = &event.key else {
        return None;
    };
    if !event.modifiers.contains(Modifiers::ctrl_or_meta()) {
        return None;
    }
    ['z', 'y']
        .into_iter()
        .find(|known| letter.eq_ignore_ascii_case(known.encode_utf8(&mut [0; 1])))
}

/// Returns whether a text field takes the key, and keeps the other keys from the window.
///
/// Pass it to `on_pre_key_down` of an `Input`. The field takes Enter, Escape, Shift and the
/// editing keys. Tab and the save key go on to the window. Shortcuts other than select all,
/// copy, cut, paste, undo and redo go nowhere. A [`TextField`](crate::TextField) without its
/// own undo hands the undo and redo keys to the window before this function sees them.
pub fn is_field_key(event: Event<KeyboardEventData>) -> bool {
    match &event.key {
        Key::Named(NamedKey::Enter | NamedKey::Escape | NamedKey::Shift) => true,
        Key::Named(NamedKey::Tab) => false,
        _ if is_save_key(&event) => false,
        _ => {
            event.stop_propagation();
            event.prevent_default();
            editor_key(&event).is_some()
        }
    }
}

/// Returns the key that a text editor takes, or `None` for a shortcut that it does not take.
///
/// An editor takes select all, copy, cut, paste, undo and redo with Ctrl, or Cmd on macOS.
/// Their letter is in lowercase. It takes every key that has neither Ctrl nor Cmd.
#[must_use]
pub fn editor_key(event: &KeyboardEventData) -> Option<Key> {
    let has_shortcut_key = event.modifiers.ctrl() || event.modifiers.meta();
    match &event.key {
        Key::Character(letter) if has_shortcut_key => {
            let letter = letter.to_lowercase();
            (event.modifiers.contains(Modifiers::ctrl_or_meta())
                && SHORTCUT_LETTERS.contains(&letter.as_str()))
            .then_some(Key::Character(letter))
        }
        key => Some(key.clone()),
    }
}
