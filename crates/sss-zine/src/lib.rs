//! What sss-zine reads from the command line when it starts.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

const PROCESS_SERIAL_NUMBER: &[u8] = b"-psn_";

/// Returns the file to open at start-up, or [`None`] when the command line names no file.
pub fn file_to_open(
    command_line: impl IntoIterator<Item = OsString>,
    working_dir: &Path,
) -> Option<PathBuf> {
    command_line
        .into_iter()
        .skip(1)
        .find(|arg| !arg.as_encoded_bytes().starts_with(PROCESS_SERIAL_NUMBER))
        .map(|arg| working_dir.join(arg))
}
