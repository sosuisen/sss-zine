use freya::{
    prelude::*,
    text_edit::{TextEditor, TextSelection},
};

use crate::vertical_layout::Geometry;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct VerticalPress {
    kind: PressEventType,
    anchor: (usize, usize),
}

pub(crate) fn reading_order_key(key: &Key) -> Option<Key> {
    match key {
        Key::Named(NamedKey::ArrowUp) => Some(Key::Named(NamedKey::ArrowLeft)),
        Key::Named(NamedKey::ArrowDown) => Some(Key::Named(NamedKey::ArrowRight)),
        _ => None,
    }
}

fn target(
    editor: &impl TextEditor,
    key: &Key,
    modifiers: Modifiers,
    geometry: &Geometry,
) -> Option<usize> {
    let position = editor.cursor_pos();
    let column = geometry.column_of(position);
    let last = geometry.columns.len().checked_sub(1)?;
    let y = geometry.caret_y(position);
    match key {
        Key::Named(NamedKey::ArrowLeft) if column < last => Some(geometry.index_in(column + 1, y)),
        Key::Named(NamedKey::ArrowLeft) => Some(editor.len_utf16_cu()),
        Key::Named(NamedKey::ArrowRight) if column > 0 => Some(geometry.index_in(column - 1, y)),
        Key::Named(NamedKey::ArrowRight) => Some(0),
        Key::Named(NamedKey::Home) if !modifiers.contains(Modifiers::ctrl_or_meta()) => {
            Some(geometry.columns[column].first)
        }
        Key::Named(NamedKey::End) if !modifiers.contains(Modifiers::ctrl_or_meta()) => {
            Some(geometry.columns[column].last)
        }
        _ => None,
    }
}

pub(crate) fn move_across(
    editor: &mut impl TextEditor,
    key: &Key,
    modifiers: Modifiers,
    geometry: &Geometry,
) -> bool {
    let Some(position) = target(editor, key, modifiers, geometry) else {
        return false;
    };
    let is_extending = modifiers.contains(Modifiers::SHIFT);
    let had_selection = editor.get_selection().is_some();
    if is_extending {
        editor.selection_mut().set_as_range();
    } else {
        editor.selection_mut().set_as_cursor();
    }
    if is_extending || !had_selection {
        let position = position.min(editor.len_utf16_cu());
        editor.selection_mut().move_to(position);
    }
    true
}

pub(crate) fn press(
    editor: &mut impl TextEditor,
    index: usize,
    location: CursorPoint,
) -> VerticalPress {
    let kind = EventsCombos::<()>::pressed(location);
    let anchor = match kind {
        PressEventType::Single => (index, index),
        PressEventType::Double => editor.find_word_boundaries(index),
        PressEventType::Triple => editor.find_line_boundaries(index),
        PressEventType::Quadruple => (0, editor.len_utf16_cu()),
    };
    *editor.selection_mut() = if kind.is_single() {
        TextSelection::new_cursor(index)
    } else {
        TextSelection::new_range(anchor)
    };
    VerticalPress { kind, anchor }
}

pub(crate) fn drag(
    editor: &mut impl TextEditor,
    press: VerticalPress,
    index: usize,
    location: CursorPoint,
) {
    EventsCombos::<()>::moved(location);
    let (start, end) = press.anchor;
    let selection = match press.kind {
        PressEventType::Single => TextSelection::new_range((start, index)),
        PressEventType::Quadruple => TextSelection::new_range(press.anchor),
        _ if (start..=end).contains(&index) => TextSelection::new_range(press.anchor),
        kind => {
            let (word_start, word_end) = if kind == PressEventType::Double {
                editor.find_word_boundaries(index)
            } else {
                editor.find_line_boundaries(index)
            };
            if index < start {
                TextSelection::new_range((end, word_start))
            } else {
                TextSelection::new_range((start, word_end))
            }
        }
    };
    if *editor.selection() != selection {
        *editor.selection_mut() = selection;
    }
}
