use std::{path::PathBuf, pin::Pin, rc::Rc};

use sss_zine_core::ExportKind;

pub(crate) type Answer = Pin<Box<dyn Future<Output = Option<PathBuf>>>>;

/// The dialogs that ask the artist for a file.
///
/// The entry point hands it to [`root`](crate::root).
/// A test hands dialogs that answer without the OS.
#[derive(Clone)]
pub struct FileDialogs {
    save: Rc<dyn Fn(String) -> Answer>,
    open: Rc<dyn Fn() -> Answer>,
    export: Rc<dyn Fn(ExportKind, String) -> Answer>,
    background_image: Rc<dyn Fn() -> Answer>,
}

impl FileDialogs {
    /// Makes the dialogs from the functions that ask.
    ///
    /// `ask_save_path` asks where to save the sheet.
    /// It takes the file name that the dialog shows at first.
    /// `ask_open_path` asks which save file to open.
    /// `ask_export_path` asks where to write the exported file of the sheet.
    /// It takes the kind of the file and the file name that the dialog shows at first.
    /// The dialog offers only that kind.
    /// `ask_background_image_path` asks which PNG, JPEG, BMP, GIF or WebP file to use as the background image.
    /// The answer of each function is the chosen file, or [`None`] when the artist
    /// cancelled the dialog.
    pub fn new<S, O, E, B>(
        ask_save_path: impl Fn(String) -> S + 'static,
        ask_open_path: impl Fn() -> O + 'static,
        ask_export_path: impl Fn(ExportKind, String) -> E + 'static,
        ask_background_image_path: impl Fn() -> B + 'static,
    ) -> Self
    where
        S: Future<Output = Option<PathBuf>> + 'static,
        O: Future<Output = Option<PathBuf>> + 'static,
        E: Future<Output = Option<PathBuf>> + 'static,
        B: Future<Output = Option<PathBuf>> + 'static,
    {
        Self {
            save: Rc::new(move |default_name| Box::pin(ask_save_path(default_name))),
            open: Rc::new(move || Box::pin(ask_open_path())),
            export: Rc::new(move |kind, default_name| {
                Box::pin(ask_export_path(kind, default_name))
            }),
            background_image: Rc::new(move || Box::pin(ask_background_image_path())),
        }
    }

    pub(crate) fn ask_save_path(&self, default_name: String) -> Answer {
        (self.save)(default_name)
    }

    pub(crate) fn ask_open_path(&self) -> Answer {
        (self.open)()
    }

    pub(crate) fn ask_export_path(&self, kind: ExportKind, default_name: String) -> Answer {
        (self.export)(kind, default_name)
    }

    pub(crate) fn ask_background_image_path(&self) -> Answer {
        (self.background_image)()
    }
}
