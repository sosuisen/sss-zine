use std::{path::PathBuf, pin::Pin, rc::Rc};

type Answer = Pin<Box<dyn Future<Output = Option<PathBuf>>>>;

/// The dialogs that ask the artist for a file.
///
/// The entry point hands it to [`root`](crate::root).
/// A test hands dialogs that answer without the OS.
#[derive(Clone)]
pub struct FileDialogs(Rc<dyn Fn(String) -> Answer>);

impl FileDialogs {
    /// Makes the dialogs from the function that asks.
    ///
    /// `ask_save_path` asks where to save the sheet.
    /// It takes the file name that the dialog shows at first.
    /// Its answer is the chosen file, or [`None`] when the artist cancelled the dialog.
    pub fn new<F>(ask_save_path: impl Fn(String) -> F + 'static) -> Self
    where
        F: Future<Output = Option<PathBuf>> + 'static,
    {
        Self(Rc::new(move |default_name| {
            Box::pin(ask_save_path(default_name))
        }))
    }

    pub(crate) fn ask_save_path(&self, default_name: String) -> Answer {
        (self.0)(default_name)
    }
}
