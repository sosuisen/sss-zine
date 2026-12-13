use std::path::PathBuf;

use freya::prelude::*;
use sss_zine_core::{PNG_EXTENSION, ZINE_EXTENSION};

use crate::FileDialogs;

const ZINE_FILTER_NAME: &str = "sss-zineのファイル";
const PNG_FILTER_NAME: &str = "PNGの画像";

impl FileDialogs {
    /// Makes the "save as" dialogs and the "open" dialog of the OS.
    pub fn os() -> Self {
        Self::new(ask_save_path, ask_open_path, ask_export_path)
    }
}

fn ask_save_path(default_name: String) -> impl Future<Output = Option<PathBuf>> {
    ask(ZINE_FILTER_NAME, ZINE_EXTENSION, move |dialog| {
        dialog.set_file_name(default_name).save_file()
    })
}

fn ask_open_path() -> impl Future<Output = Option<PathBuf>> {
    ask(
        ZINE_FILTER_NAME,
        ZINE_EXTENSION,
        rfd::AsyncFileDialog::pick_file,
    )
}

fn ask_export_path(default_name: String) -> impl Future<Output = Option<PathBuf>> {
    ask(PNG_FILTER_NAME, PNG_EXTENSION, move |dialog| {
        dialog.set_file_name(default_name).save_file()
    })
}

fn ask<F>(
    filter_name: &'static str,
    extension: &'static str,
    show: impl FnOnce(rfd::AsyncFileDialog) -> F + 'static,
) -> impl Future<Output = Option<PathBuf>>
where
    F: Future<Output = Option<rfd::FileHandle>> + 'static,
{
    let window_id = Platform::window_id();
    let dialog = Platform::get().post_callback(move |context| {
        let dialog = rfd::AsyncFileDialog::new().add_filter(filter_name, &[extension]);
        show(match context.windows.get(&window_id) {
            Some(window) => dialog.set_parent(window.window()),
            None => dialog,
        })
    });
    async move {
        let file = dialog.await.ok()?.await?;
        Some(file.path().to_path_buf())
    }
}
