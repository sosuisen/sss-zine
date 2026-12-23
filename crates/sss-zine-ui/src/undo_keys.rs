use color_picker::history_letter;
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
