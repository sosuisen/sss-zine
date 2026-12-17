//! What sss-zine reads from the command line when it starts.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

const PROCESS_SERIAL_NUMBER: &[u8] = b"-psn_";

/// Returns the file to open at start-up, or [`None`] when the command line names no file.
///
/// `command_line` starts with the name of the program, as [`std::env::args_os`] gives it.
/// The first argument after it is the file, and the other arguments are not used.
/// A relative path is joined to `working_dir`.
/// The arguments that start with `-psn_`, which macOS passes, are not files.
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
