//! What sss-zine reads from the command line when it starts.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Returns the file to open at start-up, or [`None`] when the command line names no file.
pub fn file_to_open(
    _command_line: impl IntoIterator<Item = OsString>,
    _working_dir: &Path,
) -> Option<PathBuf> {
    None
}
