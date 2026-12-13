//! The model of sss-zine.
//!
//! This crate does not depend on the GUI library, and it does not touch the outside world.
//! It takes events and returns effects.

mod background_color;
mod background_image;
mod digits;
mod effect;
mod event;
mod extension;
mod font_size;
mod image_object;
mod model;
mod object;
mod resize;
mod settings;
mod sheet;
mod sheet_size;
mod text_object;
mod zine_file;

pub use background_color::{BackgroundColor, BackgroundColorError};
pub use background_image::{
    BackgroundFrame, BackgroundImage, BackgroundImageChoice, BackgroundPlacement,
};
pub use effect::{Effect, FileEffect, ScreenEffect};
pub use event::{Event, ImageSelectedEvent, SelectedEvent, TextSelectedEvent};
pub use extension::PNG_EXTENSION;
pub use font_size::{FontSize, FontSizeError};
pub use image_object::{ImageObject, ObjectId};
pub use model::{Model, OpenFailure, SelectedImage, SelectedObject, SelectedText, Selection};
pub use object::Object;
pub use resize::ResizeHandle;
pub use sheet::{DropSide, Sheet};
pub use sheet_size::{SHEET_SIZE_PRESETS, SheetSize, SheetSizeError, SheetSizePreset};
pub use text_object::TextObject;
pub use zine_file::{MAX_SAVE_FILE_SIZE, ReadZineError, ZINE_EXTENSION, read_zine};
