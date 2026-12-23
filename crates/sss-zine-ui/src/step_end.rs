use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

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

    pub(crate) fn handler(self) -> EventHandler<()> {
        EventHandler::new(move |()| self.send())
    }

    pub(crate) fn use_on_blur<const N: usize, V: Clone + PartialEq + 'static>(
        self,
        focuses: [AccessibilityId; N],
        value: V,
    ) {
        let is_focused = focuses.map(|focus| use_focus(focus)().is_focused());
        let deps = (is_focused, value.clone());
        let mut visit = use_state(move || ([false; N], value));
        use_side_effect_with_deps(&deps, move |(is_focused, value)| {
            let (was_focused, entered_with) = visit.peek().clone();
            if was_focused == *is_focused {
                return;
            }
            let is_left = was_focused
                .iter()
                .zip(is_focused)
                .any(|(was, is)| *was && !is);
            if is_left && entered_with != *value {
                self.send();
            }
            visit.set((*is_focused, value.clone()));
        });
    }
}
