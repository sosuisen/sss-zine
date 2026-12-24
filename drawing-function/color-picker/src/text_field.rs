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
        let pointer = use_state(|| None::<CursorPoint>);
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
        if let Some(EventHandlerType::Keyboard(on_key_down)) =
            root.event_handlers.get_mut(&EventName::KeyDown)
        {
            let (input, own_undo) = (on_key_down.clone(), self.own_undo);
            *on_key_down = EventHandler::new(move |event: Event<KeyboardEventData>| {
                if own_undo || history_letter(&event).is_none() {
                    input.call(event.map(input_key));
                }
            });
        }
        ignore_still_moves(&mut root, pointer);
        Element::Element {
            key,
            element: Rc::new(root),
            elements,
        }
    }
}

fn ignore_still_moves(root: &mut RectElement, mut pointer: State<Option<CursorPoint>>) {
    if let Some(EventHandlerType::Pointer(on_down)) =
        root.event_handlers.get_mut(&EventName::PointerDown)
    {
        let input = on_down.clone();
        *on_down = EventHandler::new(move |event: Event<PointerEventData>| {
            pointer.set(Some(event.global_location()));
            input.call(event);
        });
    }
    if let Some(EventHandlerType::Pointer(on_move)) =
        root.event_handlers.get_mut(&EventName::GlobalPointerMove)
    {
        let input = on_move.clone();
        *on_move = EventHandler::new(move |event: Event<PointerEventData>| {
            let at = Some(event.global_location());
            if *pointer.peek() != at {
                pointer.set(at);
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
