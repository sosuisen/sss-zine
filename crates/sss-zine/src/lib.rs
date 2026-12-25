//! What sss-zine decides around its window: the file to open, the size of the window, the
//! area that the IME keeps clear, the fields without the IME, and the picture of the rotate cursor.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use color_picker::CursorPicture;
use freya::{
    prelude::AccessibilityRole,
    winit::dpi::{PhysicalPosition, PhysicalSize},
};
use freya_core::{
    integration::{AccessibilityId, Tree},
    node_id::NodeId,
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

/// Returns the place and the size of the `focused` element in physical pixels, or [`None`]
/// when the `tree` has no such element.
///
/// The IME opens its candidate window next to this area.
/// The margin of the element is not part of the area.
pub fn ime_cursor_area(
    tree: &Tree,
    focused: AccessibilityId,
) -> Option<(PhysicalPosition<f32>, PhysicalSize<f32>)> {
    let area = tree.layout.get(&node_of(tree, focused)?)?.visible_area();
    Some((
        PhysicalPosition::new(area.min_x(), area.min_y()),
        PhysicalSize::new(area.width(), area.height()),
    ))
}

/// Returns whether the IME is off while the `focused` element of the `tree` has the focus.
///
/// It is off in a field of one line. These fields take only numbers and color codes.
pub fn is_ime_refused(tree: &Tree, focused: AccessibilityId) -> bool {
    node_of(tree, focused)
        .and_then(|node| tree.elements.get(&node))
        .is_some_and(|element| {
            element.accessibility().builder.role() == AccessibilityRole::TextInput
        })
}

fn node_of(tree: &Tree, focused: AccessibilityId) -> Option<NodeId> {
    tree.accessibility_state
        .iter()
        .find(|(_, state)| state.a11y_id == focused)
        .map(|(node, _)| *node)
}

/// Returns the picture of the rotate cursor, `side` pixels square, which points at its middle.
///
/// # Panics
///
/// Panics if `side` is 0.
#[must_use]
pub fn rotate_cursor_picture(side: u16) -> CursorPicture {
    CursorPicture {
        pixels: sss_zine_render::rotate_cursor_pixels(side),
        hot_spot: (side / 2, side / 2),
    }
}
