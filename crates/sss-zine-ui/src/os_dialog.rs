use std::path::PathBuf;

use freya::{i18n::t, prelude::*};
use sss_zine_core::ExportKind;
use sss_zine_document::ZINE_EXTENSION;

use crate::FileDialogs;

const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "bmp", "gif", "webp", "PNG", "JPG", "JPEG", "BMP", "GIF", "WEBP",
];

impl FileDialogs {
    /// Makes the "save as" dialogs and the "open" dialogs of the OS.
    pub fn os() -> Self {
        Self::new(
            ask_save_path,
            ask_open_path,
            ask_export_path,
            ask_background_image_path,
        )
    }
}

fn ask_save_path(default_name: String) -> impl Future<Output = Option<PathBuf>> {
    ask(t!("zine-filter"), &[ZINE_EXTENSION], move |dialog| {
        dialog.set_file_name(default_name).save_file()
    })
}

fn ask_open_path() -> impl Future<Output = Option<PathBuf>> {
    ask(
        t!("zine-filter"),
        &[ZINE_EXTENSION],
        rfd::AsyncFileDialog::pick_file,
    )
}

fn ask_background_image_path() -> impl Future<Output = Option<PathBuf>> {
    ask(
        t!("image-filter"),
        IMAGE_EXTENSIONS,
        rfd::AsyncFileDialog::pick_file,
    )
}

fn ask_export_path(
    kind: ExportKind,
    default_name: String,
) -> impl Future<Output = Option<PathBuf>> {
    let filter_name = match kind {
        ExportKind::Png => t!("png-filter"),
        ExportKind::Pdf => t!("pdf-filter"),
    };
    ask(filter_name, [kind.extension()], move |dialog| {
        dialog.set_file_name(default_name).save_file()
    })
}

fn ask<F>(
    filter_name: String,
    extensions: impl AsRef<[&'static str]> + 'static,
    show: impl FnOnce(rfd::AsyncFileDialog) -> F + 'static,
) -> impl Future<Output = Option<PathBuf>>
where
    F: Future<Output = Option<rfd::FileHandle>> + 'static,
{
    let window_id = Platform::window_id();
    let dialog = Platform::get().post_callback(move |context| {
        let dialog = rfd::AsyncFileDialog::new().add_filter(filter_name, extensions.as_ref());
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
