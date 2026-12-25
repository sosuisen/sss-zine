use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use freya::prelude::*;
use freya_core::elements::rect::RectElement;
use freya_core::integration::{EventHandlerType, EventName};

use crate::keys::{editor_key, history_letter};

/// An `Input` that takes the shortcuts of sss-zine.
///
/// The letters of the shortcuts work in uppercase too. Z with Shift and the shortcut key
/// redoes. A caller that has an undo of its own turns the undo of the field off with
/// [`TextField::own_undo`].
///
/// A pointer move to the point where the pointer already is does not reach the `Input`, so a click
/// without a pointer move leaves a caret, not an empty selection.
///
/// A composition of the IME over a selected range replaces the range, as typing does.
#[derive(PartialEq)]
pub struct TextField {
    input: Input,
    own_undo: bool,
}

impl TextField {
    /// Returns the field that shows `input`.
    #[must_use]
    pub fn new(input: Input) -> Self {
        Self {
            input,
            own_undo: true,
        }
    }

    /// Returns the field with its own undo when `own_undo` is true, as it is at the start.
    ///
    /// With its own undo, the field takes the undo and redo keys and takes back its own characters:
    /// Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z, or the same with Cmd on macOS.
    /// Without it, the field does not take these keys. They go on to the window, and the caller
    /// handles them.
    #[must_use]
    pub const fn own_undo(mut self, own_undo: bool) -> Self {
        self.own_undo = own_undo;
        self
    }
}

impl Component for TextField {
    fn render(&self) -> impl IntoElement {
        let last_at = use_state(|| None::<CursorPoint>);
        let composition = use_state(|| Composition::None);
        let shown = self.input.render().into_element();
        let Element::Element {
            key,
            element,
            elements,
        } = shown
        else {
            return shown;
        };
        let mut root = Rect::try_downcast(element.as_ref())
            .expect("contract: the root element of an Input is a rect");
        let frame = replace_selection_by_composition(
            frame_with_size_of(&mut root),
            &mut root,
            has_selected_range(&elements),
            composition,
        );
        if let Some(EventHandlerType::Keyboard(on_key_down)) =
            root.event_handlers.get_mut(&EventName::KeyDown)
        {
            let (input, own_undo) = (on_key_down.clone(), self.own_undo);
            *on_key_down = EventHandler::new(move |event: Event<KeyboardEventData>| {
                if is_commit(&event, composition) {
                    input.call(event.map(|data| KeyboardEventData {
                        modifiers: Modifiers::empty(),
                        ..data
                    }));
                } else if own_undo || history_letter(&event).is_none() {
                    input.call(event.map(input_key));
                }
            });
        }
        follow_composition(&mut root, composition);
        ignore_still_moves(&mut root, last_at);
        frame
            .child(Element::Element {
                key,
                element: Rc::new(root),
                elements,
            })
            .into_element()
    }
}

fn frame_with_size_of(root: &mut RectElement) -> Rect {
    let size = &mut root.layout.layout;
    let frame = rect().width(size.width.clone()).height(size.height.clone());
    for side in [&mut size.width, &mut size.height] {
        if *side != Size::Inner {
            *side = Size::Fill;
        }
    }
    frame
}

fn has_selected_range(elements: &[Element]) -> bool {
    elements.iter().any(|element| match element {
        Element::Component { props, .. } => (&**props as &dyn Any)
            .downcast_ref::<ScrollView>()
            .is_some_and(|view| has_selected_range(view.clone().children_mut())),
        Element::Element { element, .. } => Paragraph::try_downcast(element.as_ref())
            .is_some_and(|text| text.highlights.iter().any(|(from, to)| from != to)),
    })
}

fn replace_selection_by_composition(
    frame: Rect,
    root: &mut RectElement,
    has_selected_range: bool,
    composition: State<Composition>,
) -> Rect {
    let Some(EventHandlerType::Keyboard(keys)) =
        root.event_handlers.get(&EventName::KeyDown).cloned()
    else {
        return frame;
    };
    let Some(EventHandlerType::ImePreedit(on_preedit)) =
        root.event_handlers.get_mut(&EventName::ImePreedit)
    else {
        return frame;
    };
    let input = on_preedit.clone();
    let first = Rc::new(Cell::new(None));
    *on_preedit = {
        let (input, first) = (input.clone(), first.clone());
        EventHandler::new(move |event: Event<ImePreeditEventData>| {
            let is_start = !event.text.is_empty() && *composition.peek() != Composition::Active;
            if is_start && has_selected_range {
                first.set(Some(event));
            } else {
                input.call(event);
            }
        })
    };
    frame.on_ime_preedit(move |event: Event<ImePreeditEventData>| {
        if let Some(first) = first.take() {
            keys.call(event.map(|_| typed_nothing()));
            input.call(first);
        }
    })
}

fn typed_nothing() -> KeyboardEventData {
    KeyboardEventData::new(
        Key::Character(String::new()),
        Code::Unidentified,
        Modifiers::empty(),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Composition {
    None,
    Active,
    Ended,
}

fn follow_composition(root: &mut RectElement, mut composition: State<Composition>) {
    if let Some(EventHandlerType::ImePreedit(on_preedit)) =
        root.event_handlers.get_mut(&EventName::ImePreedit)
    {
        let input = on_preedit.clone();
        *on_preedit = EventHandler::new(move |event: Event<ImePreeditEventData>| {
            let next = if !event.text.is_empty() {
                Composition::Active
            } else if *composition.peek() == Composition::None {
                Composition::None
            } else {
                Composition::Ended
            };
            input.call(event);
            composition.set(next);
        });
    }
}

fn is_commit(event: &KeyboardEventData, mut composition: State<Composition>) -> bool {
    let current = *composition.peek();
    if current == Composition::Active {
        return false;
    }
    composition.set(Composition::None);
    current == Composition::Ended
        && matches!(event.key, Key::Character(_))
        && event.code == Code::Unidentified
}

fn ignore_still_moves(root: &mut RectElement, mut last_at: State<Option<CursorPoint>>) {
    if let Some(EventHandlerType::Pointer(on_move)) =
        root.event_handlers.get_mut(&EventName::GlobalPointerMove)
    {
        let input = on_move.clone();
        *on_move = EventHandler::new(move |event: Event<PointerEventData>| {
            let at = Some(event.global_location());
            if *last_at.peek() != at {
                last_at.set(at);
                input.call(event);
            }
        });
    }
}

fn input_key(event: KeyboardEventData) -> KeyboardEventData {
    let Some(key) = editor_key(&event) else {
        return event;
    };
    let is_redo = key == Key::Character("z".to_owned())
        && event.modifiers.contains(Modifiers::ctrl_or_meta())
        && event.modifiers.shift();
    let key = if is_redo {
        Key::Character("y".to_owned())
    } else {
        key
    };
    KeyboardEventData { key, ..event }
}
