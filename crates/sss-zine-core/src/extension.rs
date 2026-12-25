use std::path::{Path, PathBuf};

use sss_zine_document::ZINE_EXTENSION;

/// The extension of the PNG file that the sheet is exported to, without the dot.
pub const PNG_EXTENSION: &str = "png";

pub(crate) fn with_extension(path: PathBuf, extension: &str) -> PathBuf {
    let has_extension = path
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension));
    if has_extension {
        return path;
    }
    let mut path = path.into_os_string();
    path.push(".");
    path.push(extension);
    PathBuf::from(path)
}

pub(crate) fn save_name_of(file_name: &str) -> String {
    Path::new(file_name)
        .with_extension(ZINE_EXTENSION)
        .to_string_lossy()
        .into_owned()
}
