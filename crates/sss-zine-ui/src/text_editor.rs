use freya::{
    prelude::*,
    text_edit::{EditableConfig, EditableEvent, EditorLine, TextEditor, UseEditable, use_editable},
};
use sss_zine_core::{Object, ObjectId, TextObject, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::objects::text_frame;

const SHORTCUT_LETTERS: [&str; 6] = ["a", "c", "x", "v", "z", "y"];

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct TextEditing {
    editable: UseEditable,
    holder: State<ParagraphHolder>,
    edited: State<Option<ObjectId>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

pub(crate) fn use_text_editing(store: State<Store>, dispatcher: State<Dispatcher>) -> TextEditing {
    let editing = TextEditing {
        editable: use_editable(String::new, EditableConfig::new),
        holder: use_state(ParagraphHolder::default),
        edited: use_state(|| None),
        store,
        dispatcher,
    };
    let selected = selected_text(&store.read());
    match selected {
        Some((id, text)) => editing.follow(id, &text),
        None => {
            let mut edited = editing.edited;
            edited.set_if_modified(None);
        }
    }
    editing
}

fn selected_text(store: &Store) -> Option<(ObjectId, String)> {
    let text = store.model().selected_object().and_then(Object::as_text)?;
    Some((text.id(), text.text().to_owned()))
}

impl TextEditing {
    fn follow(&self, id: ObjectId, text: &str) {
        let mut editable = self.editable;
        let is_same_object = *self.edited.peek() == Some(id);
        if is_same_object && editable.editor().peek().committed_text() == text {
            return;
        }
        let mut editor = editable.editor_mut().write();
        editor.clear_preedit();
        editor.set(text);
        editor.editor_history_mut().clear();
        editor.move_cursor_to(text.encode_utf16().count());
        editor.clear_selection();
        let mut edited = self.edited;
        edited.set_if_modified(Some(id));
    }

    fn follows(&self, id: ObjectId) -> bool {
        match selected_text(&self.store.peek()) {
            Some((selected, text)) if selected == id => {
                self.follow(id, &text);
                true
            }
            _ => false,
        }
    }

    fn on_key_down(&self, id: ObjectId, event: &KeyboardEventData) {
        let Some(key) = editor_key(event) else {
            return;
        };
        if !self.follows(id) {
            return;
        }
        let mut editable = self.editable;
        editable.process_event(EditableEvent::KeyDown {
            key: &key,
            modifiers: event.modifiers,
            editor_line: Some(EditorLine::SingleParagraph),
            holder: Some(&self.holder.peek()),
        });
        let text = editable.editor().peek().committed_text();
        self.send(text);
    }

    fn on_key_up(&self, event: &KeyboardEventData) {
        let mut editable = self.editable;
        editable.process_event(EditableEvent::KeyUp { key: &event.key });
    }

    pub(crate) fn press(&self, id: ObjectId, location: (f32, f32)) {
        if !self.follows(id) {
            return;
        }
        let mut editable = self.editable;
        editable.process_event(EditableEvent::Down {
            location: cursor_point(location),
            editor_line: EditorLine::SingleParagraph,
            holder: &self.holder.peek(),
        });
    }

    pub(crate) fn drag_to(&self, location: (f32, f32)) {
        let mut editable = self.editable;
        editable.process_event(EditableEvent::Move {
            location: cursor_point(location),
            editor_line: EditorLine::SingleParagraph,
            holder: &self.holder.peek(),
        });
    }

    pub(crate) fn release(&self) {
        let mut editable = self.editable;
        editable.process_event(EditableEvent::Release);
    }

    fn on_ime_preedit(&self, event: &ImePreeditEventData) {
        let mut editable = self.editable;
        let mut editor = editable.editor_mut().write();
        if event.text.is_empty() {
            editor.clear_preedit();
        } else {
            editor.set_preedit(&event.text);
        }
    }

    fn send(&self, text: String) {
        let mut store = self.store;
        if selected_text(&store.peek()).is_some_and(|(_, current)| current == text) {
            return;
        }
        self.dispatcher
            .peek()
            .selected_text(&mut store.write())
            .expect("contract: a key reaches the editor only while its text object is selected")
            .dispatch(TextSelectedEvent::TextChanged(text));
    }
}

fn cursor_point(location: (f32, f32)) -> CursorPoint {
    CursorPoint::new(f64::from(location.0), f64::from(location.1))
}

fn editor_key(event: &KeyboardEventData) -> Option<Key> {
    let has_shortcut_key = event.modifiers.ctrl() || event.modifiers.meta();
    match &event.key {
        Key::Character(letter) if has_shortcut_key => {
            let letter = letter.to_lowercase();
            SHORTCUT_LETTERS
                .contains(&letter.as_str())
                .then_some(Key::Character(letter))
        }
        key => Some(key.clone()),
    }
}

pub(crate) fn selected_text_view(
    object: &TextObject,
    editing: &TextEditing,
    scale: f32,
    layer: i16,
    focus: AccessibilityId,
) -> Element {
    let id = object.id();
    let editor = editing.editable.editor().read();
    let (before, composing, after) = editor.preedit_text_segments();
    let selection = editor.get_visible_selection(EditorLine::SingleParagraph);
    let editing = *editing;
    text_frame(object, scale, layer)
        .a11y_id(focus)
        .holder(editing.holder.read().clone())
        .span(before)
        .maybe(editor.has_preedit(), |el| {
            el.span(Span::new(composing).text_decoration(TextDecoration::Underline))
                .span(after)
        })
        .cursor_index(editor.cursor_pos())
        .cursor_color((0, 0, 0))
        .highlights(selection.map(|range| vec![range]))
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::MultilineTextInput)
        .cursor(CursorIcon::Text)
        .on_pointer_down(move |_| focus.request_focus())
        .on_key_down(move |event: Event<KeyboardEventData>| editing.on_key_down(id, &event))
        .on_key_up(move |event: Event<KeyboardEventData>| editing.on_key_up(&event))
        .on_ime_preedit(move |event: Event<ImePreeditEventData>| {
            editing.on_ime_preedit(&event);
        })
        .into_element()
}
