use freya::prelude::*;
use sss_zine_core::{ObjectId, Selection, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

#[derive(Clone, Copy)]
pub(crate) struct TextTarget {
    pub(crate) id: ObjectId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl TextTarget {
    pub(crate) fn send(mut self, event: TextSelectedEvent) {
        let (Selection::TextEditing(id) | Selection::TextToolEntering(id)) =
            self.store.peek().model().selection()
        else {
            return;
        };
        if id != self.id {
            return;
        }
        if let Some(mut text) = self
            .dispatcher
            .peek()
            .selected_text(&mut self.store.write())
        {
            text.dispatch(event);
        }
    }

    pub(crate) fn leave_tool_field(self) {
        if self.store.peek().model().selection() == Selection::TextToolEntering(self.id) {
            self.send(TextSelectedEvent::ToolFieldLeft);
        }
    }
}
