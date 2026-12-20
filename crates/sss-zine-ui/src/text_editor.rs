use std::{cell::RefCell, rc::Rc};

use color_picker::editor_key;
use freya::{
    i18n::t,
    prelude::*,
    text_edit::{EditableConfig, EditableEvent, EditorLine, TextEditor, UseEditable, use_editable},
};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{Object, ObjectId, Rotation, TextObject, WritingMode};
use sss_zine_render::{Resources, vertical::Caret};

use crate::{
    FontFamilies,
    object_look::upright_height,
    objects::{text_frame, vertical_frame},
    vertical_editor::{self, VerticalPress},
    vertical_text::{Marks, VerticalHolder, VerticalLaidOut, with_vertical_editor},
};

type LaidOut = Rc<RefCell<Option<(ObjectId, String)>>>;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct TextEditing {
    editable: UseEditable,
    holder: State<ParagraphHolder>,
    edited: State<Option<ObjectId>>,
    laid_out: State<LaidOut>,
    shown_height: State<Option<(ObjectId, f32)>>,
    waiting_caret: State<Option<(ObjectId, (f32, f32))>>,
    vertical: State<VerticalHolder>,
    vertical_press: State<Option<VerticalPress>>,
    vertical_upstream: State<Option<usize>>,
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
        vertical: use_state(VerticalHolder::default),
        vertical_press: use_state(|| None),
        vertical_upstream: use_state(|| None),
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

fn is_vertical(store: &Store) -> bool {
    store
        .model()
        .selected_object()
        .and_then(Object::as_text)
        .is_some_and(|text| text.writing_mode() == WritingMode::VerticalRl)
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
        if is_vertical(&self.store.peek()) {
            if let Some(caret) = self.move_across(&key, event.modifiers) {
                self.set_upstream(caret);
                return;
            }
            self.set_upstream(Caret::default());
            let key = vertical_editor::reading_order_key(&key).unwrap_or(key);
            editable.process_event(EditableEvent::KeyDown {
                key: &key,
                modifiers: event.modifiers,
                editor_line: Some(EditorLine::SingleParagraph),
                holder: None,
            });
            self.send(editable.editor().peek().committed_text());
            return;
        }
        editable.process_event(EditableEvent::KeyDown {
            key: &key,
            modifiers: event.modifiers,
            editor_line: Some(EditorLine::SingleParagraph),
            holder: Some(&self.holder.peek()),
        });
        let text = editable.editor().peek().committed_text();
        self.send(text);
    }

    fn with_layout<R>(&self, read: impl FnOnce(&VerticalLaidOut) -> Option<R>) -> Option<R> {
        let holder = self.vertical.peek().clone();
        let laid_out = holder.borrow();
        laid_out.as_ref().and_then(read)
    }

    fn vertical_caret(&self) -> Caret {
        let index = self.editable.editor().peek().cursor_pos();
        Caret {
            index,
            is_upstream: *self.vertical_upstream.peek() == Some(index),
        }
    }

    fn set_upstream(&self, caret: Caret) {
        let mut upstream = self.vertical_upstream;
        upstream.set_if_modified(caret.is_upstream.then_some(caret.index));
    }

    fn move_across(&self, key: &Key, modifiers: Modifiers) -> Option<Caret> {
        let caret = self.vertical_caret();
        let mut editable = self.editable;
        self.with_layout(|laid_out| {
            let mut editor = editable.editor_mut().write();
            vertical_editor::move_across(&mut *editor, (key, modifiers), &laid_out.geometry, caret)
        })
    }

    fn vertical_index(&self, location: (f32, f32)) -> Option<Caret> {
        self.with_layout(|laid_out| {
            let factor = laid_out.scale_factor;
            Some(
                laid_out
                    .geometry
                    .index_at((location.0 * factor, location.1 * factor)),
            )
        })
    }

    fn is_laid_out(&self, id: ObjectId) -> bool {
        let shown = self.editable.editor().peek().to_string();
        if is_vertical(&self.store.peek()) {
            return self
                .vertical
                .peek()
                .borrow()
                .as_ref()
                .is_some_and(|laid_out| laid_out.id == id && laid_out.text == shown);
        }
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
        self.place_waiting_caret(id);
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
        let mut editable = self.editable;
        editable.process_event(EditableEvent::KeyUp { key: &event.key });
    }

    pub(crate) fn press(&self, id: ObjectId, location: (f32, f32)) {
        if !self.follows(id) || !self.is_laid_out(id) {
            return;
        }
        let mut editable = self.editable;
        if is_vertical(&self.store.peek()) {
            if let Some(caret) = self.vertical_index(location) {
                let mut editor = editable.editor_mut().write();
                let press =
                    vertical_editor::press(&mut *editor, caret.index, cursor_point(location));
                let mut vertical_press = self.vertical_press;
                vertical_press.set(Some(press));
                self.set_upstream(caret);
            }
            return;
        }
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
        if is_vertical(&self.store.peek()) {
            let press = *self.vertical_press.peek();
            if let (Some(press), Some(caret)) = (press, self.vertical_index(location)) {
                let mut editor = editable.editor_mut().write();
                vertical_editor::drag(&mut *editor, press, caret.index, cursor_point(location));
                self.set_upstream(caret);
            }
            return;
        }
        editable.process_event(EditableEvent::Move {
            location: cursor_point(location),
            editor_line: EditorLine::SingleParagraph,
            holder: &self.holder.peek(),
        });
    }

    pub(crate) fn release(&self) {
        let mut vertical_press = self.vertical_press;
        vertical_press.set_if_modified(None);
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

pub(crate) fn selected_text_view(
    object: &TextObject,
    rotation: Rotation,
    (editing, resources, families): (&TextEditing, &Rc<Resources>, &FontFamilies),
    scale: f32,
    layer: i16,
    focus: AccessibilityId,
) -> Element {
    if object.writing_mode() == WritingMode::VerticalRl {
        return selected_vertical_view(object, (editing, resources), (scale, layer), focus);
    }
    let id = object.id();
    let upright = (rotation, object.width() as f32 * scale);
    let editor = editing.editable.editor().read();
    let (before, composing, after) = editor.preedit_text_segments();
    let selection = editor.get_visible_selection(EditorLine::SingleParagraph);
    let editing = *editing;
    *editing.laid_out.peek().borrow_mut() = Some((id, editor.to_string()));
    text_frame(
        object,
        object.font_family().filter(|family| families.has(family)),
        scale,
        layer,
    )
    .a11y_alt(t!("text-object"))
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

fn ime_anchor(editing: &TextEditing, caret: Caret) -> (f32, f32, f32) {
    editing
        .with_layout(|laid_out| {
            let factor = laid_out.scale_factor;
            let geometry = &laid_out.geometry;
            let left = geometry.caret_column_left(caret)?;
            Some((
                left / factor - 1.,
                geometry.caret_y(caret) / factor,
                geometry.em() / factor,
            ))
        })
        .unwrap_or((0., 0., 1.))
}

fn selected_vertical_view(
    object: &TextObject,
    (editing, resources): (&TextEditing, &Rc<Resources>),
    (scale, layer): (f32, i16),
    focus: AccessibilityId,
) -> Element {
    let id = object.id();
    let editor = editing.editable.editor().read();
    let (before, composing, _) = editor.preedit_text_segments();
    let composing_start = before.encode_utf16().count();
    let caret = editing.vertical_caret();
    let marks = Marks {
        caret: Some(caret),
        selection: editor.get_visible_selection(EditorLine::SingleParagraph),
        composing: editor.has_preedit().then(|| {
            (
                composing_start,
                composing_start + composing.encode_utf16().count(),
            )
        }),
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
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::MultilineTextInput)
        .on_key_down(move |event: Event<KeyboardEventData>| editing.on_key_down(id, &event))
        .on_ime_preedit(move |event: Event<ImePreeditEventData>| {
            editing.on_ime_preedit(&event);
        });
    let frame = vertical_frame(object, scale, layer)
        .a11y_alt(t!("text-object"))
        .cursor(CursorIcon::Text)
        .on_sized(move |_: Event<SizedEventData>| editing.place_waiting_caret(id))
        .child(anchor);
    with_vertical_editor(
        frame,
        (object, editor.to_string()),
        (marks, editing.vertical.peek().clone()),
        (scale, resources.clone()),
    )
}
