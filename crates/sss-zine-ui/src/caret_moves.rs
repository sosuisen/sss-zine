use freya::{
    prelude::*,
    text_edit::{TextEditor, TextSelection},
};

use sss_zine_render::{Caret, Geometry};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Press {
    kind: PressEventType,
    anchor: (usize, usize),
}

pub(crate) fn reading_order_key(key: &Key, geometry: &Geometry) -> Option<Key> {
    if !geometry.is_vertical() {
        return None;
    }
    match key {
        Key::Named(NamedKey::ArrowUp) => Some(Key::Named(NamedKey::ArrowLeft)),
        Key::Named(NamedKey::ArrowDown) => Some(Key::Named(NamedKey::ArrowRight)),
        _ => None,
    }
}

fn line_keys(geometry: &Geometry) -> (NamedKey, NamedKey) {
    if geometry.is_vertical() {
        (NamedKey::ArrowLeft, NamedKey::ArrowRight)
    } else {
        (NamedKey::ArrowDown, NamedKey::ArrowUp)
    }
}

pub(crate) struct Moved {
    pub(crate) caret: Caret,
    pub(crate) remembered: Option<f32>,
}

impl Moved {
    fn to(caret: Caret) -> Self {
        Self {
            caret,
            remembered: None,
        }
    }

    fn along(geometry: &Geometry, line: usize, offset: f32) -> Self {
        Self {
            caret: geometry.index_in(line, offset),
            remembered: Some(offset),
        }
    }
}

fn target(
    (key, modifiers): (&Key, Modifiers),
    geometry: &Geometry,
    caret: Caret,
    remembered: Option<f32>,
) -> Option<Moved> {
    let line = geometry.line_of(caret);
    let last = geometry.line_count().checked_sub(1)?;
    let offset = remembered.unwrap_or_else(|| geometry.caret_offset(caret));
    let is_whole_text = modifiers.contains(Modifiers::ctrl_or_meta());
    let (next, previous) = line_keys(geometry);
    match key {
        Key::Named(key) if *key == next && line < last => {
            Some(Moved::along(geometry, line + 1, offset))
        }
        Key::Named(key) if *key == next => Some(Moved::to(Caret {
            index: geometry.line_ends(last).1,
            is_upstream: true,
        })),
        Key::Named(key) if *key == previous && line > 0 => {
            Some(Moved::along(geometry, line - 1, offset))
        }
        Key::Named(key) if *key == previous => Some(Moved::to(Caret::at(0))),
        Key::Named(NamedKey::Home) if !is_whole_text => {
            Some(Moved::to(Caret::at(geometry.line_ends(line).0)))
        }
        Key::Named(NamedKey::End) if !is_whole_text => Some(Moved::to(Caret {
            index: geometry.line_ends(line).1,
            is_upstream: true,
        })),
        _ => None,
    }
}

fn selection_end(
    editor: &impl TextEditor,
    (key, modifiers): (&Key, Modifiers),
    geometry: &Geometry,
) -> Option<usize> {
    let (start, end) = editor.get_selection().filter(|(start, end)| start != end)?;
    let (backward, forward) = if geometry.is_vertical() {
        (NamedKey::ArrowUp, NamedKey::ArrowDown)
    } else {
        (NamedKey::ArrowLeft, NamedKey::ArrowRight)
    };
    match key {
        _ if !modifiers.is_empty() => None,
        Key::Named(key) if *key == backward => Some(start.min(end)),
        Key::Named(key) if *key == forward => Some(start.max(end)),
        _ => None,
    }
}

pub(crate) fn move_across(
    editor: &mut impl TextEditor,
    (key, modifiers): (&Key, Modifiers),
    geometry: &Geometry,
    (caret, remembered): (Caret, Option<f32>),
) -> Option<Moved> {
    if let Some(end) = selection_end(editor, (key, modifiers), geometry) {
        *editor.selection_mut() = TextSelection::new_cursor(end);
        return Some(Moved::to(Caret::at(end)));
    }
    let moved = target((key, modifiers), geometry, caret, remembered)?;
    if modifiers.contains(Modifiers::SHIFT) {
        editor.selection_mut().set_as_range();
    } else {
        editor.selection_mut().set_as_cursor();
    }
    editor.selection_mut().move_to(moved.caret.index);
    Some(moved)
}

pub(crate) fn press(
    editor: &mut impl TextEditor,
    index: usize,
    location: CursorPoint,
    is_extending: bool,
) -> Press {
    let kind = EventsCombos::<()>::pressed(location);
    if is_extending && kind.is_single() {
        let start = editor
            .get_selection()
            .map_or(editor.cursor_pos(), |(start, _)| start);
        *editor.selection_mut() = TextSelection::new_range((start, index));
        return Press {
            kind,
            anchor: (start, start),
        };
    }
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
    Press { kind, anchor }
}

pub(crate) fn drag(
    editor: &mut impl TextEditor,
    press: Press,
    index: usize,
    location: CursorPoint,
) {
    EventsCombos::<()>::moved(location);
    let (start, end) = press.anchor;
    *editor.selection_mut() = match press.kind {
        PressEventType::Single => TextSelection::new_range((start, index)),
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
}
