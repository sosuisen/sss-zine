//! The preview window of a drawing function.
//!
//! It calls the drawing function as a plain Rust function, without wasm.

use drawing_function_sdk::{Arguments, Draw};
use freya::prelude::*;

pub mod export;
mod export_row;
mod fields;
pub mod model;
mod picture;
mod screen;

pub use screen::screen;

const WINDOW_SIZE: (f64, f64) = (960., 640.);

/// Opens the preview window of the drawing function `T` and returns when the window closes.
///
/// # Panics
///
/// Panics if the window cannot be opened.
pub fn run<T: Arguments + Draw>() {
    let plugin = model::Plugin::of::<T>();
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || screen(&plugin, None))
                .with_title(T::NAME)
                .with_size(WINDOW_SIZE.0, WINDOW_SIZE.1),
        ),
    );
}
