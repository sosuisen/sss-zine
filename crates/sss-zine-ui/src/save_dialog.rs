use std::{path::PathBuf, pin::Pin, rc::Rc};

use crate::os_dialog;

type Answer = Pin<Box<dyn Future<Output = Option<PathBuf>>>>;

/// The dialog that asks the artist where to save the sheet.
///
/// The entry point hands it to [`root`](crate::root).
/// A test hands a dialog that answers without the OS.
#[derive(Clone)]
pub struct SaveDialog(Rc<dyn Fn(String) -> Answer>);

impl SaveDialog {
    /// Makes a dialog from the function that asks.
    ///
    /// `ask` takes the file name that the dialog shows at first.
    /// Its answer is the chosen file, or [`None`] when the artist cancelled the dialog.
    pub fn new<F>(ask: impl Fn(String) -> F + 'static) -> Self
    where
        F: Future<Output = Option<PathBuf>> + 'static,
    {
        Self(Rc::new(move |default_name| Box::pin(ask(default_name))))
    }

    /// Makes the "save as" dialog of the OS.
    pub fn os() -> Self {
        Self::new(os_dialog::ask_save_path)
    }

    pub(crate) fn ask(&self, default_name: String) -> Answer {
        (self.0)(default_name)
    }
}
