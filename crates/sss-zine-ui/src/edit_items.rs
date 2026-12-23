use freya::prelude::*;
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

type OnSheet = Callback<(), Option<EnabledEditItems>>;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct EditItems {
    on_sheet: State<Option<EnabledEditItems>>,
    sheet: State<Option<OnSheet>>,
    composed_in: State<Option<AccessibilityId>>,
}

impl EditItems {
    pub(crate) fn use_new(menu_bar: Option<MenuBar>) -> Self {
        let items = Self {
            on_sheet: use_state(|| None),
            sheet: use_state(|| None),
            composed_in: use_state(|| None),
        };
        use_side_effect(move || {
            if let Some(menu_bar) = &menu_bar {
                menu_bar.tell_edit_items(items.enabled());
            }
        });
        let mut composed_in = items.composed_in;
        use_side_effect(move || {
            let window = Platform::get().current_window();
            let focused = *window.focused_accessibility_id.read();
            if composed_in.peek().is_some_and(|field| field != focused) {
                composed_in.set(None);
            }
        });
        items
    }

    pub(crate) fn enabled(self) -> EnabledEditItems {
        match *self.on_sheet.read() {
            Some(_) if has_field_focus() => EnabledEditItems::ALL,
            items => items.unwrap_or_default(),
        }
    }

    pub(crate) fn are_stopped(self) -> bool {
        let sheet = self.sheet.peek().clone();
        sheet.is_none_or(|sheet| self.is_composing() || sheet.call(()).is_none())
    }

    pub(crate) fn on_ime_preedit(mut self, event: &ImePreeditEventData) {
        let focused = *Platform::get()
            .current_window()
            .focused_accessibility_id
            .peek();
        self.composed_in
            .set_if_modified((!event.text.is_empty()).then_some(focused));
    }

    fn is_composing(self) -> bool {
        let window = Platform::get().current_window();
        *self.composed_in.read() == Some(*window.focused_accessibility_id.read())
    }

    pub(crate) fn use_follow(mut self, on_sheet: impl Fn() -> Option<EnabledEditItems> + 'static) {
        let sheet = Callback::new(move |()| on_sheet());
        use_side_effect(move || {
            self.sheet.set(Some(sheet.clone()));
            let items = if self.is_composing() {
                None
            } else {
                sheet.call(())
            };
            self.on_sheet.set_if_modified(items);
        });
        use_drop(move || {
            self.sheet.set(None);
            self.on_sheet.set_if_modified(None);
        });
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
