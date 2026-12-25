use std::rc::Rc;

use color_picker::{editor_key, history_letter};
use freya::{
    i18n::t,
    prelude::*,
    text_edit::{EditableConfig, EditableEvent, EditorLine, TextEditor, UseEditable, use_editable},
};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{Object, ObjectId, Rotation, TextObject, WritingMode};
use sss_zine_render::{Caret, Resources, TextLayout};

use crate::{
    caret_moves::{self, Press},
    edited_text::{LaidOut, LayoutHolder, Marks, with_edited_text},
    object_look::upright_height,
    objects::{horizontal_frame, vertical_frame},
    step_end::StepEnd,
};

#[derive(Clone, Copy, PartialEq)]
enum Change {
    Insert,
    Delete,
}

type Place = (usize, Option<(usize, usize)>);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct TextEditing {
    editable: UseEditable,
    edited: State<Option<ObjectId>>,
    shown_height: State<Option<(ObjectId, f32)>>,
    waiting_caret: State<Option<(ObjectId, (f32, f32))>>,
    layout: State<LayoutHolder>,
    pressed: State<Option<Press>>,
    upstream: State<Option<usize>>,
    line_place: State<Option<(Rc<TextLayout>, f32)>>,
    is_extending: State<bool>,
    focused_clause: State<Option<(usize, usize)>>,
    has_composed: State<bool>,
    last_change: State<Option<Change>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

pub(crate) fn use_text_editing(store: State<Store>, dispatcher: State<Dispatcher>) -> TextEditing {
    let editing = TextEditing {
        editable: use_editable(String::new, EditableConfig::new),
        edited: use_state(|| None),
        shown_height: use_state(|| None),
        waiting_caret: use_state(|| None),
        layout: use_state(LayoutHolder::default),
        pressed: use_state(|| None),
        upstream: use_state(|| None),
        line_place: use_state(|| None),
        is_extending: use_state(|| false),
        focused_clause: use_state(|| None),
        has_composed: use_state(|| false),
        last_change: use_state(|| None),
        store,
        dispatcher,
    };
    let selected = selected_text(&store.read());
    editing.drop_waiting_caret_unless(selected.as_ref().map(|(id, _)| *id));
    match selected {
        Some((id, text)) => editing.follow(id, &text),
        None => {
            let mut edited = editing.edited;
            edited.set_if_modified(None);
        }
    }
    if !editing.shows_caret() {
        editing.drop_composing();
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
        let end = if is_same_object {
            end_of_the_change(&editor.committed_text(), text)
        } else {
            text.encode_utf16().count()
        };
        editor.clear_preedit();
        editor.set(text);
        editor.editor_history_mut().clear();
        let caret = match end.checked_sub(1) {
            Some(last) => editor.grapheme_cluster_at(last).end,
            None => 0,
        };
        editor.move_cursor_to(caret);
        editor.clear_selection();
        self.forget_line_place();
        self.set_upstream(Caret::default());
        let mut last_change = self.last_change;
        last_change.set_if_modified(None);
        let mut edited = self.edited;
        edited.set_if_modified(Some(id));
    }

    pub(crate) fn drop_composing(&self) {
        let mut editable = self.editable;
        if editable.editor().peek().has_preedit() {
            editable.editor_mut().write().clear_preedit();
        }
    }

    fn shows_caret(&self) -> bool {
        self.store.peek().model().shows_text_caret()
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
        if event.key == Key::Named(NamedKey::Shift) {
            let mut is_extending = self.is_extending;
            is_extending.set_if_modified(true);
        }
        let is_commit = self.is_commit(event);
        let committed;
        let event = if is_commit {
            committed = KeyboardEventData {
                modifiers: Modifiers::empty(),
                ..event.clone()
            };
            &committed
        } else {
            event
        };
        if history_letter(event).is_some() {
            return;
        }
        let Some(key) = editor_key(event) else {
            return;
        };
        if !self.shows_caret() || !self.follows(id) {
            return;
        }
        let mut editable = self.editable;
        let from = self.place();
        if let Some(caret) = self.move_across(&key, event.modifiers) {
            self.set_upstream(caret);
            self.end_typing_if_moved(from);
            return;
        }
        self.set_upstream(Caret::default());
        let (change, is_whole) = change_by(&key, event.modifiers);
        let key = self
            .with_layout(|laid_out| {
                caret_moves::reading_order_key(&key, laid_out.layout.geometry())
            })
            .unwrap_or(key);
        if key == Key::Named(NamedKey::Enter) {
            self.remove_selected_range();
        }
        editable.process_event(EditableEvent::KeyDown {
            key: &key,
            modifiers: event.modifiers,
            editor_line: Some(EditorLine::SingleParagraph),
            holder: None,
        });
        let text = editable.editor().peek().committed_text();
        if self.is_text_of_the_model(&text) {
            self.end_typing_if_moved(from);
            return;
        }
        self.send_change(change, text);
        if is_whole || is_commit {
            self.end_typing();
        }
    }

    fn send_change(&self, change: Change, text: String) {
        let mut last_change = self.last_change;
        if *last_change.peek() != Some(change) {
            self.end_typing();
        }
        self.send(text);
        last_change.set(Some(change));
    }

    fn remove_selected_range(&self) {
        let mut editable = self.editable;
        let Some((start, end)) = editable.editor().peek().get_selection_range() else {
            return;
        };
        let text = {
            let mut editor = editable.editor_mut().write();
            editor.remove(start..end);
            editor.clear_selection();
            editor.move_cursor_to(start);
            editor.committed_text()
        };
        self.set_upstream(Caret::default());
        self.send_change(Change::Insert, text);
    }

    fn is_commit(&self, event: &KeyboardEventData) -> bool {
        if self.editable.editor().peek().has_preedit() {
            return false;
        }
        let mut has_composed = self.has_composed;
        let is_commit = *has_composed.peek()
            && matches!(event.key, Key::Character(_))
            && event.code == Code::Unidentified;
        has_composed.set_if_modified(false);
        is_commit
    }

    fn place(&self) -> Place {
        let editor = self.editable.editor().peek();
        (editor.cursor_pos(), editor.get_selection())
    }

    fn end_typing_if_moved(&self, from: Place) {
        if self.place() != from {
            self.end_typing();
        }
    }

    fn end_typing(&self) {
        let mut last_change = self.last_change;
        if last_change.peek().is_some() {
            last_change.set(None);
            StepEnd::new(self.store, self.dispatcher).send();
        }
    }

    pub(crate) fn is_composing(&self) -> bool {
        self.editable.editor().read().has_preedit()
    }

    fn with_layout<R>(&self, read: impl FnOnce(&LaidOut) -> Option<R>) -> Option<R> {
        let holder = self.layout.peek().clone();
        let laid_out = holder.borrow();
        laid_out.as_ref().and_then(read)
    }

    fn caret(&self) -> Caret {
        let index = self.editable.editor().peek().cursor_pos();
        Caret {
            index,
            is_upstream: *self.upstream.peek() == Some(index),
        }
    }

    fn set_upstream(&self, caret: Caret) {
        let mut upstream = self.upstream;
        upstream.set_if_modified(caret.is_upstream.then_some(caret.index));
    }

    fn forget_line_place(&self) {
        let mut line_place = self.line_place;
        line_place.set(None);
    }

    fn move_across(&self, key: &Key, modifiers: Modifiers) -> Option<Caret> {
        let caret = self.caret();
        let mut editable = self.editable;
        let mut line_place = self.line_place;
        let kept = line_place.peek().clone();
        let moved = self.with_layout(|laid_out| {
            let remembered = kept
                .filter(|(layout, _)| Rc::ptr_eq(layout, &laid_out.layout))
                .map(|(_, offset)| offset);
            let mut editor = editable.editor_mut().write();
            let moved = caret_moves::move_across(
                &mut *editor,
                (key, modifiers),
                laid_out.layout.geometry(),
                (caret, remembered),
            )?;
            let place = moved
                .remembered
                .map(|offset| (laid_out.layout.clone(), offset));
            Some((moved.caret, place))
        });
        line_place.set(moved.as_ref().and_then(|(_, place)| place.clone()));
        moved.map(|(caret, _)| caret)
    }

    fn index_at(&self, location: (f32, f32)) -> Option<Caret> {
        self.with_layout(|laid_out| {
            let factor = laid_out.scale_factor;
            Some(
                laid_out
                    .layout
                    .geometry()
                    .index_at((location.0 * factor, location.1 * factor)),
            )
        })
    }

    fn is_laid_out(&self, id: ObjectId) -> bool {
        let shown = self.editable.editor().peek().to_string();
        let scale = self.store.peek().model().scale();
        self.layout
            .peek()
            .borrow()
            .as_ref()
            .is_some_and(|laid_out| {
                laid_out.id == id && laid_out.text == shown && Some(laid_out.scale) == scale
            })
    }

    fn on_sized(&self, id: ObjectId, upright: (Rotation, f32), event: &SizedEventData) {
        let mut shown_height = self.shown_height;
        let height = upright_height(upright.0, upright.1, event.area.size);
        shown_height.set_if_modified(Some((id, height)));
        self.place_waiting_caret(id);
    }

    fn drop_waiting_caret_unless(&self, selected: Option<ObjectId>) {
        let mut waiting_caret = self.waiting_caret;
        let is_other = waiting_caret
            .peek()
            .is_some_and(|(waiting, _)| Some(waiting) != selected);
        if is_other {
            waiting_caret.set(None);
        }
    }

    fn place_waiting_caret(&self, id: ObjectId) {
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
        if event.key == Key::Named(NamedKey::Shift) {
            let mut is_extending = self.is_extending;
            is_extending.set_if_modified(false);
        }
        let mut editable = self.editable;
        editable.process_event(EditableEvent::KeyUp { key: &event.key });
    }

    pub(crate) fn press(&self, id: ObjectId, location: (f32, f32)) {
        if !self.follows(id) {
            return;
        }
        if !self.is_laid_out(id) {
            let mut waiting_caret = self.waiting_caret;
            waiting_caret.set(Some((id, location)));
            return;
        }
        let mut editable = self.editable;
        if let Some(caret) = self.index_at(location) {
            let from = self.place();
            let press = caret_moves::press(
                &mut *editable.editor_mut().write(),
                caret.index,
                cursor_point(location),
                *self.is_extending.peek(),
            );
            self.end_typing_if_moved(from);
            let mut pressed = self.pressed;
            pressed.set(Some(press));
            self.set_upstream(caret);
            self.forget_line_place();
        }
    }

    pub(crate) fn drag_to(&self, id: ObjectId, location: (f32, f32)) {
        if !self.is_laid_out(id) {
            return;
        }
        let mut editable = self.editable;
        let press = *self.pressed.peek();
        if let (Some(press), Some(caret)) = (press, self.index_at(location)) {
            let from = self.place();
            caret_moves::drag(
                &mut *editable.editor_mut().write(),
                press,
                caret.index,
                cursor_point(location),
            );
            self.end_typing_if_moved(from);
            self.set_upstream(caret);
            self.forget_line_place();
        }
    }

    pub(crate) fn release(&self) {
        let mut pressed = self.pressed;
        pressed.set_if_modified(None);
        let mut editable = self.editable;
        editable.process_event(EditableEvent::Release);
    }

    fn on_ime_preedit(&self, id: ObjectId, event: &ImePreeditEventData) {
        if !self.shows_caret() || !self.follows(id) {
            return;
        }
        self.forget_line_place();
        let mut focused_clause = self.focused_clause;
        focused_clause.set_if_modified(event.cursor.and_then(|ends| utf16_ends(&event.text, ends)));
        if !event.text.is_empty() && !self.editable.editor().peek().has_preedit() {
            self.remove_selected_range();
        }
        let mut editable = self.editable;
        let mut editor = editable.editor_mut().write();
        if event.text.is_empty() {
            editor.clear_preedit();
        } else {
            editor.set_preedit(&event.text);
            let mut has_composed = self.has_composed;
            has_composed.set_if_modified(true);
        }
    }

    fn is_text_of_the_model(&self, text: &str) -> bool {
        selected_text(&self.store.peek()).is_some_and(|(_, current)| current == text)
    }

    fn send(&self, text: String) {
        let mut store = self.store;
        self.dispatcher
            .peek()
            .selected_text(&mut store.write())
            .expect("contract: a key reaches the editor only while its text object is selected")
            .dispatch(TextSelectedEvent::TextChanged(text));
    }
}

fn change_by(key: &Key, modifiers: Modifiers) -> (Change, bool) {
    let has_shortcut_key = modifiers.contains(Modifiers::ctrl_or_meta());
    match key {
        Key::Named(NamedKey::Backspace | NamedKey::Delete) => (Change::Delete, false),
        Key::Named(NamedKey::Enter) => (Change::Insert, true),
        Key::Character(_) if has_shortcut_key => (Change::Insert, true),
        Key::Character(typed) => (Change::Insert, typed.ends_with(char::is_whitespace)),
        _ => (Change::Insert, false),
    }
}

fn end_of_the_change(old: &str, new: &str) -> usize {
    let units = |text: &str| text.encode_utf16().collect::<Vec<_>>();
    let (old, new) = (units(old), units(new));
    let same = |pairs: &mut dyn Iterator<Item = (&u16, &u16)>| {
        pairs.take_while(|(old, new)| old == new).count()
    };
    let before = same(&mut old.iter().zip(&new));
    let after = same(&mut old[before..].iter().rev().zip(new[before..].iter().rev()));
    new.len() - after
}

fn utf16_ends(text: &str, (from, to): (usize, usize)) -> Option<(usize, usize)> {
    let place = |byte: usize| Some(text.get(..byte)?.encode_utf16().count());
    Some((place(from)?, place(to)?))
}

fn cursor_point(location: (f32, f32)) -> CursorPoint {
    CursorPoint::new(f64::from(location.0), f64::from(location.1))
}

pub(crate) fn selected_text_view(
    object: &TextObject,
    rotation: Rotation,
    (editing, resources): (&TextEditing, &Rc<Resources>),
    (scale, layer): (f32, i16),
    focus: AccessibilityId,
) -> Element {
    let id = object.id();
    let upright = (rotation, object.width() as f32 * scale);
    let editor = editing.editable.editor().read();
    let (before, composing, _) = editor.preedit_text_segments();
    let composing_start = before.encode_utf16().count();
    let caret = editing.caret();
    let focused_clause = *editing.focused_clause.read();
    let shows_caret = editing.shows_caret();
    let marks = Marks {
        caret: shows_caret.then_some(caret),
        selection: editor
            .get_visible_selection(EditorLine::SingleParagraph)
            .filter(|_| shows_caret),
        composing: editor.has_preedit().then(|| {
            (
                composing_start,
                composing_start + composing.encode_utf16().count(),
            )
        }),
        focused_clause: focused_clause
            .filter(|_| editor.has_preedit())
            .map(|(from, to)| (composing_start + from, composing_start + to)),
    };
    let anchor_caret = if editor.has_preedit() {
        Caret::at(composing_start)
    } else {
        caret
    };
    let (left, top, height) = ime_anchor(editing, anchor_caret);
    let editing = *editing;
    let anchor = rect()
        .position(Position::new_absolute().left(left).top(top))
        .width(Size::px(1.))
        .height(Size::px(height))
        .a11y_id(focus)
        .a11y_focusable(shows_caret)
        .a11y_role(AccessibilityRole::MultilineTextInput)
        .on_key_down(move |event: Event<KeyboardEventData>| editing.on_key_down(id, &event))
        .on_global_key_up(move |event: Event<KeyboardEventData>| editing.on_key_up(&event))
        .on_ime_preedit(move |event: Event<ImePreeditEventData>| {
            editing.on_ime_preedit(id, &event);
        });
    let frame = match object.writing_mode() {
        WritingMode::VerticalRl => vertical_frame(object, scale, layer)
            .on_sized(move |_: Event<SizedEventData>| editing.place_waiting_caret(id)),
        WritingMode::HorizontalTb => horizontal_frame(object, scale, layer)
            .on_pointer_down(move |_| focus.request_focus())
            .on_sized(move |event: Event<SizedEventData>| editing.on_sized(id, upright, &event)),
    };
    let frame = frame
        .a11y_alt(t!("text-object"))
        .cursor(CursorIcon::Text)
        .child(anchor);
    with_edited_text(
        frame,
        (object, editor.to_string()),
        (marks, editing.layout.peek().clone()),
        (scale, resources.clone()),
    )
}

fn ime_anchor(editing: &TextEditing, caret: Caret) -> (f32, f32, f32) {
    editing
        .with_layout(|laid_out| {
            let factor = laid_out.scale_factor;
            let geometry = laid_out.layout.geometry();
            let (left, top, _, bottom) = geometry.caret_bar(caret)?;
            Some(if geometry.is_vertical() {
                (left / factor - 1., top / factor, geometry.em() / factor)
            } else {
                (left / factor, top / factor, (bottom - top) / factor)
            })
        })
        .unwrap_or((0., 0., 1.))
}
