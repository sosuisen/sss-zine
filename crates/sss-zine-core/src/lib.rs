//! The model of sss-zine.
//!
//! This crate does not depend on the GUI library, and it does not touch the outside world.
//! It takes events and returns effects.

mod effect;
mod image_object;
mod model;
mod object;
mod settings;
mod sheet_size;
mod text_object;
mod zine_file;

pub use effect::{Effect, FileEffect, ScreenEffect};
pub use image_object::{ImageObject, ObjectId};
pub use model::{
    DropSide, Event, Model, SelectedEvent, SelectedObject, SelectedText, Selection, Sheet,
    TextSelectedEvent,
};
pub use object::Object;
pub use sheet_size::{SHEET_SIZE_PRESETS, SheetSize, SheetSizeError, SheetSizePreset};
pub use text_object::TextObject;
pub use zine_file::{ReadZineError, ZINE_EXTENSION, read_zine};
