use freya::prelude::*;
use futures_channel::mpsc::channel;
use futures_util::StreamExt;

use crate::{
    EditCommand,
    edit_items::{EditItems, has_field_focus},
    menu_bar::Screen,
};

#[derive(Clone, Copy, PartialEq)]
struct Focused {
    id: AccessibilityId,
    is_field: bool,
}

impl Focused {
    fn now() -> Self {
        Self {
            id: *Platform::get()
                .current_window()
                .focused_accessibility_id
                .read(),
            is_field: has_field_focus(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct EditSteps {
    pub(crate) items: EditItems,
    screen: Screen,
    settled: State<Option<Focused>>,
    waiting: State<Vec<EditCommand>>,
}

impl EditSteps {
    pub(crate) fn use_new(screen: Screen, items: EditItems) -> Self {
        let mut steps = Self {
            items,
            screen,
            settled: use_state(|| None),
            waiting: use_state(Vec::new),
        };
        let focused = *use_memo(Focused::now).read();
        let mut sender = use_hook(|| {
            let (sender, mut changes) = channel(0);
            spawn(async move {
                while changes.next().await.is_some() {
                    steps.advance();
                }
            });
            sender
        });
        use_side_effect_with_deps(&focused, move |focused| {
            steps.settled.set_if_modified(Some(*focused));
            let _ = sender.try_send(());
        });
        steps
    }

    pub(crate) fn press(mut self, command: EditCommand) {
        self.waiting.write().push(command);
        self.advance();
    }

    fn advance(mut self) {
        if self.waiting.peek().is_empty() {
            return;
        }
        if self.items.are_stopped() {
            self.waiting.write().clear();
            return;
        }
        let focused = Focused::now();
        if *self.settled.peek() != Some(focused) {
            return;
        }
        if focused.is_field {
            focused.id.request_unfocus();
            return;
        }
        let commands = std::mem::take(&mut *self.waiting.write());
        for command in commands {
            self.screen.press_edit(command);
        }
    }
}
