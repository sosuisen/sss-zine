use freya::prelude::*;

use crate::EditCommand;

pub(crate) fn undo_key(event: &KeyboardEventData) -> Option<EditCommand> {
    let letter = history_letter(event)?;
    match (letter, event.modifiers.shift()) {
        ('z', false) => Some(EditCommand::Undo),
        ('z', true) => Some(EditCommand::Redo),
        (_, false) if !cfg!(target_os = "macos") => Some(EditCommand::Redo),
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
