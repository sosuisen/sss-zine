use std::{cell::RefCell, rc::Rc};

use freya::prelude::{CloseDecision, Platform};

type CloseGuard = Rc<dyn Fn() -> CloseDecision>;

/// Ends the app, when the artist quits, and answers the close button of the window.
#[derive(Clone)]
pub struct AppExit {
    exit: Rc<dyn Fn()>,
    close: Rc<RefCell<Option<CloseGuard>>>,
}

impl AppExit {
    /// Returns the exit that asks Freya to close the window and end the app.
    pub fn platform() -> Self {
        Self::new(|| Platform::get().exit())
    }

    /// Returns the exit that calls `exit`.
    pub fn new(exit: impl Fn() + 'static) -> Self {
        Self {
            exit: Rc::new(exit),
            close: Rc::default(),
        }
    }

    /// Returns whether the window may close, for the close button of the window.
    ///
    /// Call it from the close hook of the window (`WindowConfig::with_on_close`).
    /// With unsaved changes, it returns [`CloseDecision::KeepOpen`] and makes the screen ask
    /// the artist whether to save; the app ends after the answer. Without them, and before
    /// the screen is shown, it returns [`CloseDecision::Close`].
    pub fn on_close(&self) -> CloseDecision {
        let close = self.close.borrow().clone();
        close.map_or(CloseDecision::Close, |close| close())
    }

    pub(crate) fn guard_close(&self, close: impl Fn() -> CloseDecision + 'static) {
        *self.close.borrow_mut() = Some(Rc::new(close));
    }

    pub(crate) fn exit(&self) {
        (self.exit)();
    }
}
