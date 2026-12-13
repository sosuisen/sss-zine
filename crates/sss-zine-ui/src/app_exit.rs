use std::rc::Rc;

use freya::prelude::Platform;

/// Ends the app, when the artist presses 「終了」 in the file menu.
#[derive(Clone)]
pub struct AppExit(Rc<dyn Fn()>);

impl AppExit {
    /// Returns the exit that asks Freya to close the window and end the app.
    pub fn platform() -> Self {
        Self::new(|| Platform::get().exit())
    }

    /// Returns the exit that calls `exit`.
    pub fn new(exit: impl Fn() + 'static) -> Self {
        Self(Rc::new(exit))
    }

    pub(crate) fn exit(&self) {
        (self.0)();
    }
}
