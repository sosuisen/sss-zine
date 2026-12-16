use freya::prelude::*;
use sss_zine_core::ObjectId;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ObjectOptions {
    closed: State<bool>,
}

impl ObjectOptions {
    pub(crate) fn new() -> Self {
        Self {
            closed: use_state(|| false),
        }
    }

    pub(crate) fn use_open_at_each_selection(self, selected: Option<ObjectId>) {
        use_side_effect_with_deps(&selected, move |_| self.open());
    }

    pub(crate) fn is_open(self) -> bool {
        !*self.closed.read()
    }

    pub(crate) fn open(mut self) {
        self.closed.set_if_modified(false);
    }

    pub(crate) fn close(mut self) {
        self.closed.set_if_modified(true);
    }
}
