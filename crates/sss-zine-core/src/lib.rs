//! The model of sss-zine.
//!
//! This crate does not depend on the GUI library.

mod geometry;
mod image_object;
mod model;
mod settings;
mod sheet_size;

pub use geometry::sheet_point;
pub use image_object::{ImageObject, ObjectId};
pub use model::{Event, Model, SelectedEvent, SelectedObject, Selection, Sheet};
pub use sheet_size::{SHEET_SIZE_PRESETS, SheetSize, SheetSizeError, SheetSizePreset};
