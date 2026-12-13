use std::{path::PathBuf, pin::Pin, rc::Rc};

pub(crate) type Answer = Pin<Box<dyn Future<Output = Option<PathBuf>>>>;

/// The dialogs that ask the artist for a file.
///
/// The entry point hands it to [`root`](crate::root).
/// A test hands dialogs that answer without the OS.
#[derive(Clone)]
pub struct FileDialogs {
    save: Rc<dyn Fn(String) -> Answer>,
    open: Rc<dyn Fn() -> Answer>,
}

impl FileDialogs {
    /// Makes the dialogs from the functions that ask.
    ///
    /// `ask_save_path` asks where to save the sheet.
    /// It takes the file name that the dialog shows at first.
    /// `ask_open_path` asks which save file to open.
    /// The answer of each function is the chosen file, or [`None`] when the artist
    /// cancelled the dialog.
    pub fn new<S, O>(
        ask_save_path: impl Fn(String) -> S + 'static,
        ask_open_path: impl Fn() -> O + 'static,
    ) -> Self
    where
        S: Future<Output = Option<PathBuf>> + 'static,
        O: Future<Output = Option<PathBuf>> + 'static,
    {
        Self {
            save: Rc::new(move |default_name| Box::pin(ask_save_path(default_name))),
            open: Rc::new(move || Box::pin(ask_open_path())),
        }
    }

    pub(crate) fn ask_save_path(&self, default_name: String) -> Answer {
        (self.save)(default_name)
    }

    pub(crate) fn ask_open_path(&self) -> Answer {
        (self.open)()
    }
}
