//! The model of sss-zine.
//!
//! This crate does not depend on the GUI library.

mod model;
mod settings;
mod sheet_size;

pub use model::{Event, Model, Sheet};
pub use sheet_size::{SHEET_SIZE_PRESETS, SheetSize, SheetSizeError, SheetSizePreset};
