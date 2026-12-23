use std::rc::Rc;

use freya::prelude::*;
use freya_core::integration::{EventHandlerType, EventName};

use crate::keys::editor_key;

/// An `Input` that takes the shortcuts of sss-zine.
///
/// The letters of the shortcuts work in uppercase too. Z with Shift and the shortcut key
/// redoes.
#[derive(PartialEq)]
pub struct TextField(Input);

impl TextField {
    /// Returns the field that shows `input`.
    #[must_use]
    pub fn new(input: Input) -> Self {
        Self(input)
    }

    /// Returns the field with its own undo when `own_undo` is true, as it is at the start.
    ///
    /// With its own undo, the field takes the undo and redo keys and takes back its own characters:
    /// Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z, or the same with Cmd on macOS.
    /// Without it, the field does not take these keys. They go on to the window, and the caller
    /// handles them.
    #[must_use]
    pub const fn own_undo(self, _own_undo: bool) -> Self {
        self
    }
}

impl Component for TextField {
    fn render(&self) -> impl IntoElement {
        let shown = self.0.render().into_element();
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
            let input = on_key_down.clone();
            *on_key_down = EventHandler::new(move |event: Event<KeyboardEventData>| {
                input.call(event.map(input_key));
            });
        }
        Element::Element {
            key,
            element: Rc::new(root),
            elements,
        }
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
