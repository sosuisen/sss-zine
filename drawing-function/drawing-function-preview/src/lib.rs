//! The preview window of a drawing function.
//!
//! It calls the drawing function as a plain Rust function, without wasm.

use std::path::Path;

use color_picker::EyedropperCursor;
use drawing_function_api::localized_text;
use drawing_function_sdk::{Arguments, Draw};
use export::Exporter;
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
/// The window has no export row. Use [`run_in`] to get it.
///
/// # Panics
///
/// Panics if the window cannot be opened.
pub fn run<T: Arguments + Draw>() {
    open::<T>(None);
}

/// Opens the preview window of the drawing function `T` with the export row.
///
/// It returns when the window closes. `manifest_dir` is the folder of the package of the
/// plugin, and `package` is its name: pass `env!("CARGO_MANIFEST_DIR")` and
/// `env!("CARGO_PKG_NAME")`. The Export button runs `cargo wasm` in that folder. Then it
/// copies `dist/<namespace>.<package>.wasm` into the plugin folder of the app. The namespace
/// is [`Arguments::NAMESPACE`].
///
/// # Panics
///
/// Panics if the window cannot be opened.
pub fn run_in<T: Arguments + Draw>(manifest_dir: &str, package: &str) {
    open::<T>(Some(Exporter::of_package(
        Path::new(manifest_dir),
        T::NAMESPACE,
        package,
        export::plugin_folder(),
    )));
}

fn open<T: Arguments + Draw>(exporter: Option<Exporter>) {
    let plugin = model::Plugin::of::<T>();
    let title = String::leak(
        localized_text(&plugin.name, "en")
            .unwrap_or_default()
            .to_owned(),
    );
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || screen(&plugin, exporter.as_ref()))
                .with_title(title)
                .with_root_context(EyedropperCursor::of_window())
                .with_size(WINDOW_SIZE.0, WINDOW_SIZE.1),
        ),
    );
}
