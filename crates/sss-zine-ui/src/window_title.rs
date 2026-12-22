use std::rc::Rc;

use freya::prelude::*;
use sss_zine_dispatcher::Store;

/// Puts a title in the title bar of the window.
///
/// The screen calls it with the title at the start, and each time the title changes. The
/// entry point provides it as a root context of the window
/// (`WindowConfig::with_root_context`), because only the window has a title bar. Without it,
/// the title of the window does not change.
#[derive(Clone)]
pub struct WindowTitle(Rc<dyn Fn(String)>);

impl WindowTitle {
    /// Returns the window title that calls `show` with each new title.
    pub fn new(show: impl Fn(String) + 'static) -> Self {
        Self(Rc::new(show))
    }
}

pub(crate) fn use_window_title(store: State<Store>) {
    let shown = use_hook(try_consume_root_context::<WindowTitle>);
    let title = use_memo(move || store.read().model().window_title());
    use_side_effect(move || {
        let title = title.read().clone();
        if let Some(shown) = &shown {
            (shown.0)(title);
        }
    });
}
