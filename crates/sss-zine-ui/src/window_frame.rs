use std::{future::Future, rc::Rc};

use freya::prelude::*;
use futures_util::future::{FutureExt, LocalBoxFuture};
use sss_zine_core::{Event as ModelEvent, WindowSize};
use sss_zine_dispatcher::{Dispatcher, Store};

/// Tells whether the window shows a size of its own: it is not maximized, minimized or
/// full screen.
///
/// The screen keeps the size of the window in the settings only while the window shows a
/// size of its own. The entry point provides it as a root context of the window
/// (`WindowConfig::with_root_context`). Without it, the screen keeps no size.
#[derive(Clone)]
pub struct WindowFrame(Rc<dyn Fn() -> LocalBoxFuture<'static, bool>>);

impl WindowFrame {
    /// Returns the frame that asks `shows_own_size` each time the window takes a new size.
    ///
    /// It is called while the screen renders, and the answer may come later.
    pub fn new<F: Future<Output = bool> + 'static>(
        shows_own_size: impl Fn() -> F + 'static,
    ) -> Self {
        Self(Rc::new(move || shows_own_size().boxed_local()))
    }
}

pub(crate) fn use_kept_window_size(store: State<Store>, dispatcher: State<Dispatcher>) {
    let frame = use_hook(try_consume_root_context::<WindowFrame>);
    let root_size = Platform::get().current_window().root_size;
    use_side_effect(move || {
        let size = *root_size.read();
        let Some(frame) = &frame else {
            return;
        };
        let Ok(size) = WindowSize::new(size.width, size.height) else {
            return;
        };
        let shows_own_size = (frame.0)();
        spawn(async move {
            if shows_own_size.await {
                let mut store = store;
                dispatcher
                    .peek()
                    .dispatch(&mut store.write(), ModelEvent::WindowResized(size));
            }
        });
    });
}
