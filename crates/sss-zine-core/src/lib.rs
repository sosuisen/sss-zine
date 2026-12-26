//! The model of sss-zine.
//!
//! This crate does not depend on the GUI library, and it does not touch the outside world.
//! It takes events and returns effects.
//! The sheet and the objects that the model holds are the values of `sss-zine-document`.

mod background_image_choice;
mod dialog_position;
mod drawing;
mod effect;
mod event;
mod extension;
mod language;
mod model;
mod object_geometry;
mod resize;
mod scroll;
mod settings;
mod sheet_actions;
mod window_size;
mod zoom;

pub use background_image_choice::BackgroundImageChoice;
pub use dialog_position::{DialogPosition, DialogPositionError, FloatingDialog};
pub use drawing::{
    AddDrawingFailure, DrawFailure, Drawing, DrawingFields, DrawingFunction,
    DrawingFunctionMetadata, DrawingPanel, UsageFailure, without_plugin_extension,
};
pub use effect::{Effect, FileEffect, ScreenEffect};
pub use event::{
    Arrow, DrawingSelectedEvent, Event, ImageSelectedEvent, SelectedEvent, TextSelectedEvent,
};
pub use extension::{PDF_EXTENSION, PNG_EXTENSION};
pub use language::Language;
pub use model::{
    Leave, Model, OpenFailure, SelectedDrawing, SelectedImage, SelectedObject, SelectedText,
    Selection,
};
pub use object_geometry::ObjectGeometry;
pub use resize::ResizeHandle;
pub use scroll::{ScrollAxis, ScrollBar};
pub use settings::COLOR_HISTORY_LIMIT;
pub use sheet_actions::{DropSide, SheetOrder};
pub use window_size::{WindowSize, WindowSizeError};
pub use zoom::{Zoom, fit_scale};
