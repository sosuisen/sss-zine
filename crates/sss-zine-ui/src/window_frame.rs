use std::{future::Future, rc::Rc, time::Duration};

use freya::prelude::*;
use futures_util::future::{FutureExt, LocalBoxFuture};
use sss_zine_core::{Event as ModelEvent, WindowSize};
use sss_zine_dispatcher::{Dispatcher, Store};

const SETTLE_TIME: Duration = Duration::from_millis(500);

type OwnSize = LocalBoxFuture<'static, Option<(f32, f32)>>;

/// Gives the size of the window, while the window shows a size of its own: it is not
/// maximized, minimized or full screen.
///
/// The screen keeps the size of the window in the settings only while the window shows a
/// size of its own. The entry point provides it as a root context of the window
/// (`WindowConfig::with_root_context`). Without it, the screen keeps no size.
#[derive(Clone)]
pub struct WindowFrame(Rc<dyn Fn() -> OwnSize>);

impl WindowFrame {
    /// Returns the frame that asks `own_size` for the width and the height of the window in
    /// logical pixels, or [`None`] when the window shows no size of its own.
    ///
    /// The screen calls it after the size of the window stops changing for a moment. The
    /// answer may come later.
    pub fn new<F: Future<Output = Option<(f32, f32)>> + 'static>(
        own_size: impl Fn() -> F + 'static,
    ) -> Self {
        Self(Rc::new(move || own_size().boxed_local()))
    }
}

pub(crate) fn use_kept_window_size(store: State<Store>, dispatcher: State<Dispatcher>) {
    let frame = use_hook(try_consume_root_context::<WindowFrame>);
    let root_size = Platform::get().current_window().root_size;
    let mut has_started = use_state(|| false);
    let mut waiting = use_state(|| None::<TaskHandle>);
    use_side_effect(move || {
        root_size.read();
        if !*has_started.peek() {
            has_started.set(true);
            return;
        }
        let Some(frame) = frame.clone() else {
            return;
        };
        if let Some(task) = waiting.peek().as_ref() {
            task.cancel();
        }
        waiting.set(Some(spawn(async move {
            timer(SETTLE_TIME).await;
            let size = (frame.0)()
                .await
                .and_then(|(width, height)| WindowSize::new(width, height).ok());
            if let Some(size) = size {
                let mut store = store;
                dispatcher
                    .peek()
                    .dispatch(&mut store.write(), ModelEvent::WindowResized(size));
            }
        })));
    });
}
