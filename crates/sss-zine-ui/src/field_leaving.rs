use freya::prelude::*;
use futures_channel::mpsc::{Receiver, channel};
use futures_util::StreamExt;

use crate::edit_items::has_field_focus;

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

pub(crate) struct FieldLeaving {
    handled: State<Option<Focused>>,
    changes: Receiver<()>,
}

impl FieldLeaving {
    pub(crate) fn use_for(run: impl FnOnce(Self)) {
        let focused = *use_memo(Focused::now).read();
        let mut rendered = use_state(|| None);
        let mut handled = use_state(|| None);
        let mut sender = use_hook(|| {
            let (sender, changes) = channel(0);
            run(Self { handled, changes });
            sender
        });
        use_side_effect_with_deps(&focused, move |focused| {
            rendered.set_if_modified(Some(*focused));
        });
        let rendered = *rendered.read();
        use_side_effect_with_deps(&rendered, move |rendered| {
            handled.set_if_modified(*rendered);
            let _ = sender.try_send(());
        });
    }

    pub(crate) async fn leave_field(&mut self) {
        loop {
            let focused = Focused::now();
            if *self.handled.peek() == Some(focused) {
                if !focused.is_field {
                    return;
                }
                focused.id.request_unfocus();
            }
            if self.changes.next().await.is_none() {
                return;
            }
        }
    }
}
