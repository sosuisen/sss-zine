use freya::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum UndoKey {
    Undo,
    Redo,
}

pub(crate) fn undo_key(event: &KeyboardEventData) -> Option<UndoKey> {
    let letter = history_letter(event)?;
    match (letter, event.modifiers.shift()) {
        ('z', false) => Some(UndoKey::Undo),
        ('z', true) => Some(UndoKey::Redo),
        (_, false) if !cfg!(target_os = "macos") => Some(UndoKey::Redo),
        _ => None,
    }
}

pub(crate) fn history_letter(event: &KeyboardEventData) -> Option<char> {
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
