//! What sss-zine decides when it starts: the file to open and the size of the window.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use sss_zine_core::WindowSize;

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

/// The size of the window in logical pixels, when the settings keep none.
pub const DEFAULT_WINDOW_SIZE: (f64, f64) = (1024., 768.);

/// The share of each side of the screen that the window may take at the start.
pub const SCREEN_SHARE: f64 = 0.9;

/// Returns the width and the height in logical pixels that the window opens with.
///
/// It is the `kept` size of the settings, or [`DEFAULT_WINDOW_SIZE`] when they keep none.
/// A side that is longer than [`SCREEN_SHARE`] of the same side of the `screen` in logical
/// pixels becomes that long, so that the title bar and the taskbar or the Dock fit around it.
/// When the screen is not known, the size is used as it is.
pub fn window_size(kept: Option<WindowSize>, screen: Option<(f64, f64)>) -> (f64, f64) {
    let (width, height) = kept.map_or(DEFAULT_WINDOW_SIZE, |size| {
        (f64::from(size.width()), f64::from(size.height()))
    });
    screen.map_or((width, height), |(screen_width, screen_height)| {
        (
            width.min(screen_width * SCREEN_SHARE),
            height.min(screen_height * SCREEN_SHARE),
        )
    })
}
