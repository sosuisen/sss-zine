use std::rc::Rc;

use freya::prelude::try_consume_root_context;

/// Shows the rotate cursor, a curved double arrow, while the pointer is over the rotate
/// handle or drags it.
///
/// The screen calls it when the pointer enters the rotate handle, unless the space key is
/// held for moving the view. The window keeps the cursor until the cursor of the OS that the
/// screen asks for changes. The entry point provides
/// it as a root context of the window (`WindowConfig::with_root_context`), because only the
/// window can show a cursor of its own picture. Without it, the screen shows only the cursor
/// of the OS for the rotate handle.
#[derive(Clone)]
pub struct RotateCursor(Rc<dyn Fn()>);

impl RotateCursor {
    /// Returns the rotate cursor that calls `show` to show its picture.
    pub fn new(show: impl Fn() + 'static) -> Self {
        Self(Rc::new(show))
    }

    pub(crate) fn provided() -> Option<Self> {
        try_consume_root_context::<Self>()
    }

    pub(crate) fn show(&self) {
        (self.0)();
    }
}
