use freya::prelude::*;
use freya_core::integration::{KeyboardEventName, PlatformEvent};
use sss_zine_core::Event as ModelEvent;

use crate::{MenuBar, random_number};

/// An item of the edit menu, in the menu bar of the OS or in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditCommand {
    /// Takes back the last step.
    Undo,
    /// Does the step that was taken back again.
    Redo,
}

impl EditCommand {
    /// Returns the press and the release of the key of the item.
    ///
    /// The menu bar of the OS takes the key away from the window, and gives these events to
    /// the window instead. The window then does what its own key does, in a field, in a text
    /// object and on the sheet. `held` are the modifier keys that the artist holds down now.
    /// The release has them, so the window does not take a key for held after a click on the
    /// item.
    pub fn key_events(self, held: Modifiers) -> [PlatformEvent; 2] {
        let (letter, shift) = match self {
            Self::Undo => ("z", Modifiers::empty()),
            Self::Redo => ("Z", Modifiers::SHIFT),
        };
        [
            (
                KeyboardEventName::KeyDown,
                Modifiers::ctrl_or_meta() | shift,
            ),
            (KeyboardEventName::KeyUp, held),
        ]
        .map(|(name, modifiers)| PlatformEvent::Keyboard {
            name,
            key: Key::Character(letter.to_owned()),
            code: Code::KeyZ,
            modifiers,
        })
    }

    pub(crate) fn event(self) -> ModelEvent {
        let random = random_number();
        match self {
            Self::Undo => ModelEvent::UndoPressed { random },
            Self::Redo => ModelEvent::RedoPressed { random },
        }
    }
}

/// Which items of the edit menu the artist can choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnabledEditItems {
    /// Whether the undo item can be chosen.
    pub undo: bool,
    /// Whether the redo item can be chosen.
    pub redo: bool,
}

impl EnabledEditItems {
    const ALL: Self = Self {
        undo: true,
        redo: true,
    };
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct EditItems(State<EnabledEditItems>);

impl EditItems {
    pub(crate) fn use_new(menu_bar: Option<MenuBar>) -> Self {
        let items = Self(use_state(EnabledEditItems::default));
        use_side_effect(move || {
            if let Some(menu_bar) = &menu_bar {
                menu_bar.tell_edit_items(if has_field_focus() {
                    EnabledEditItems::ALL
                } else {
                    items.enabled()
                });
            }
        });
        items
    }

    pub(crate) fn enabled(self) -> EnabledEditItems {
        *self.0.read()
    }

    pub(crate) fn use_follow(mut self, enabled: impl Fn() -> EnabledEditItems + 'static) {
        use_side_effect(move || self.0.set_if_modified(enabled()));
        use_drop(move || self.0.set_if_modified(EnabledEditItems::default()));
    }
}

pub(crate) fn has_field_focus() -> bool {
    Platform::get()
        .current_window()
        .focused_accessibility_node
        .read()
        .role()
        == AccessibilityRole::TextInput
}
