use std::rc::Rc;

use freya::prelude::{Platform, try_consume_root_context};

/// Opens a web page when the artist presses a link.
///
/// The tests provide their own browser as a root context of the window
/// (`WindowConfig::with_root_context`). Without it, the screen opens the page in the default
/// browser of the OS.
#[derive(Clone)]
pub struct Browser(Rc<dyn Fn(&str)>);

impl Browser {
    /// Returns the browser that calls `open` with the URL of the page.
    pub fn new(open: impl Fn(&str) + 'static) -> Self {
        Self(Rc::new(open))
    }

    /// Returns the browser that asks Freya to open the page in the default browser of the OS.
    pub fn platform() -> Self {
        Self::new(|url| Platform::get().open_url(url))
    }

    pub(crate) fn provided() -> Self {
        try_consume_root_context::<Self>().unwrap_or_else(Self::platform)
    }

    pub(crate) fn open(&self, url: &str) {
        (self.0)(url);
    }
}
