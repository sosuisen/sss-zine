use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;

use crate::random_number;

/// An item of the edit menu, in the menu bar of the OS or in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditCommand {
    /// Takes back the last step.
    Undo,
    /// Does the step that was taken back again.
    Redo,
}

impl EditCommand {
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

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct EditItems(State<EnabledEditItems>);

impl EditItems {
    pub(crate) fn use_new() -> Self {
        Self(use_state(EnabledEditItems::default))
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
