use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::color_code::use_apply_on_blur;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct StepEnd {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl StepEnd {
    pub(crate) fn new(store: State<Store>, dispatcher: State<Dispatcher>) -> Self {
        Self { store, dispatcher }
    }

    pub(crate) fn send(mut self) {
        self.dispatcher
            .peek()
            .dispatch(&mut self.store.write(), ModelEvent::StepEnded);
    }

    pub(crate) fn send_after_a_field(self) {
        let is_typing = self.store.peek().model().is_typing_step_open();
        if !is_typing {
            self.send();
        }
    }

    pub(crate) fn use_on_blur<const N: usize>(self, focuses: [AccessibilityId; N]) {
        use_apply_on_blur(focuses, move || self.send_after_a_field());
    }
}
