use std::{cell::RefCell, rc::Rc};

use freya::{
    prelude::*,
    text_edit::{EditableConfig, EditableEvent, EditorLine, TextEditor, UseEditable, use_editable},
};
use sss_zine_core::{Object, ObjectId, Rotation, TextObject, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{is_save_key, object_look::upright_height, objects::text_frame};

const SHORTCUT_LETTERS: [&str; 6] = ["a", "c", "x", "v", "z", "y"];

type LaidOut = Rc<RefCell<Option<(ObjectId, String)>>>;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct TextEditing {
    editable: UseEditable,
    holder: State<ParagraphHolder>,
    edited: State<Option<ObjectId>>,
    laid_out: State<LaidOut>,
    shown_height: State<Option<(ObjectId, f32)>>,
    waiting_caret: State<Option<(ObjectId, (f32, f32))>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

pub(crate) fn use_text_editing(store: State<Store>, dispatcher: State<Dispatcher>) -> TextEditing {
    let editing = TextEditing {
        editable: use_editable(String::new, EditableConfig::new),
        holder: use_state(ParagraphHolder::default),
        edited: use_state(|| None),
        laid_out: use_state(|| Rc::new(RefCell::new(None))),
        shown_height: use_state(|| None),
        waiting_caret: use_state(|| None),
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

    fn is_laid_out(&self, id: ObjectId) -> bool {
        let shown = self.editable.editor().peek().to_string();
        self.laid_out
            .peek()
            .borrow()
            .as_ref()
            .is_some_and(|(laid_out, text)| *laid_out == id && *text == shown)
    }

    fn on_sized(&self, id: ObjectId, upright: (Rotation, f32), event: &SizedEventData) {
        let mut shown_height = self.shown_height;
        let height = upright_height(upright.0, upright.1, event.area.size);
        shown_height.set_if_modified(Some((id, height)));
        let mut waiting_caret = self.waiting_caret;
        let waiting = *waiting_caret.peek();
        if let Some((waiting, location)) = waiting
            && waiting == id
        {
            waiting_caret.set(None);
            self.place_caret(id, location);
        }
    }

    pub(crate) fn place_caret(&self, id: ObjectId, location: (f32, f32)) {
        if self.follows(id) && !self.is_laid_out(id) {
            let mut waiting_caret = self.waiting_caret;
            waiting_caret.set(Some((id, location)));
            return;
        }
        self.press(id, location);
        self.release();
    }

    pub(crate) fn shown_height(&self, id: ObjectId) -> Option<f32> {
        let (shown, height) = (*self.shown_height.peek())?;
        (shown == id).then_some(height)
    }

    pub(crate) fn read_shown_height(&self, id: ObjectId) -> Option<f32> {
        let (shown, height) = (*self.shown_height.read())?;
        (shown == id).then_some(height)
    }

    fn on_key_up(&self, event: &KeyboardEventData) {
        let mut editable = self.editable;
        editable.process_event(EditableEvent::KeyUp { key: &event.key });
    }

    pub(crate) fn press(&self, id: ObjectId, location: (f32, f32)) {
        if !self.follows(id) || !self.is_laid_out(id) {
            return;
        }
        let mut editable = self.editable;
        editable.process_event(EditableEvent::Down {
            location: cursor_point(location),
            editor_line: EditorLine::SingleParagraph,
            holder: &self.holder.peek(),
        });
    }

    pub(crate) fn drag_to(&self, id: ObjectId, location: (f32, f32)) {
        if !self.is_laid_out(id) {
            return;
        }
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

pub(crate) fn is_field_key(event: Event<KeyboardEventData>) -> bool {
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

fn editor_key(event: &KeyboardEventData) -> Option<Key> {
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

pub(crate) fn selected_text_view(
    object: &TextObject,
    rotation: Rotation,
    editing: &TextEditing,
    scale: f32,
    layer: i16,
    focus: AccessibilityId,
) -> Element {
    let id = object.id();
    let upright = (rotation, object.width() as f32 * scale);
    let editor = editing.editable.editor().read();
    let (before, composing, after) = editor.preedit_text_segments();
    let selection = editor.get_visible_selection(EditorLine::SingleParagraph);
    let editing = *editing;
    *editing.laid_out.peek().borrow_mut() = Some((id, editor.to_string()));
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
        .on_global_key_up(move |event: Event<KeyboardEventData>| editing.on_key_up(&event))
        .on_sized(move |event: Event<SizedEventData>| editing.on_sized(id, upright, &event))
        .on_ime_preedit(move |event: Event<ImePreeditEventData>| {
            editing.on_ime_preedit(&event);
        })
        .into_element()
}
