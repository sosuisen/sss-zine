use freya::prelude::*;
use sss_zine_core::{Selection, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::ObjectId;

#[derive(Clone, Copy)]
pub(crate) struct TextTarget {
    pub(crate) id: ObjectId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl TextTarget {
    pub(crate) fn send(mut self, event: TextSelectedEvent) {
        if self.store.peek().model().selection() != Selection::TextSelected(self.id) {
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
