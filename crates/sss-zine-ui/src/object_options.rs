use freya::prelude::*;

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
