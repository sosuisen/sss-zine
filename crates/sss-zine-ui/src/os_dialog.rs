use std::path::PathBuf;

use freya::prelude::*;
use sss_zine_core::ZINE_EXTENSION;

use crate::FileDialogs;

const FILTER_NAME: &str = "sss-zineのファイル";

impl FileDialogs {
    /// Makes the "save as" dialog of the OS.
    pub fn os() -> Self {
        Self::new(ask_save_path)
    }
}

fn ask_save_path(default_name: String) -> impl Future<Output = Option<PathBuf>> {
    let window_id = Platform::window_id();
    let dialog = Platform::get().post_callback(move |context| {
        let dialog = rfd::AsyncFileDialog::new()
            .add_filter(FILTER_NAME, &[ZINE_EXTENSION])
            .set_file_name(default_name);
        match context.windows.get(&window_id) {
            Some(window) => dialog.set_parent(window.window()),
            None => dialog,
        }
        .save_file()
    });
    async move {
        let file = dialog.await.ok()?.await?;
        Some(file.path().to_path_buf())
    }
}
