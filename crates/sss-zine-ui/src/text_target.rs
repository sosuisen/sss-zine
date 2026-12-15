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
}

impl TextTarget {
    pub(crate) fn press_tool_field(self) {
        if self.selection() == Selection::TextEditing(self.id) {
            self.send(TextSelectedEvent::ToolFieldPressed);
        }
    }

    pub(crate) fn leave_tool_field(self) {
        if self.selection() == Selection::TextToolEntering(self.id) {
            self.send(TextSelectedEvent::ToolFieldLeft);
        }
    }

    fn selection(self) -> Selection {
        self.store.peek().model().selection()
    }
}

pub(crate) fn tool_field(mut area: State<Area>, field: impl IntoElement) -> Rect {
    rect()
        .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
        .child(field)
}
