//! The model of sss-zine.
//!
//! This crate does not depend on the GUI library, and it does not touch the outside world.
//! It takes events and returns effects.

mod background_image;
mod background_image_choice;
mod blend_mode;
mod digits;
mod drawing;
mod drawing_object;
mod effect;
mod event;
mod extension;
mod font_size;
mod frame;
mod hundredths;
mod image_object;
mod language;
mod letter_spacing;
mod line_height;
mod model;
mod object;
mod object_geometry;
mod opacity;
mod resize;
mod rgb_color;
mod rotation;
mod scroll;
mod settings;
mod sheet;
mod sheet_actions;
mod sheet_size;
mod text_format;
mod text_object;
mod text_shadow;
mod window_size;
mod zine_file;
mod zoom;

pub use background_image::{BackgroundFrame, BackgroundImage, BackgroundPlacement};
pub use background_image_choice::BackgroundImageChoice;
pub use blend_mode::BlendMode;
pub use drawing::{
    AddDrawingFailure, DrawFailure, Drawing, DrawingFields, DrawingFunction,
    DrawingFunctionMetadata, DrawingPanel, UsageFailure, without_plugin_extension,
};
pub use drawing_object::DrawingObject;
pub use effect::{Effect, FileEffect, ScreenEffect};
pub use event::{
    DrawingSelectedEvent, Event, ImageSelectedEvent, SelectedEvent, TextSelectedEvent,
};
pub use extension::PNG_EXTENSION;
pub use font_size::{FontSize, FontSizeError};
pub use frame::Frame;
pub use hundredths::Hundredths;
pub use image_object::{DecodedImage, ImageObject, ObjectId};
pub use language::Language;
pub use letter_spacing::{LetterSpacing, LetterSpacingError};
pub use line_height::{LineHeight, LineHeightError};
pub use model::{
    Leave, Model, OpenFailure, SelectedDrawing, SelectedImage, SelectedObject, SelectedText,
    Selection,
};
pub use object::Object;
pub use object_geometry::ObjectGeometry;
pub use opacity::{Opacity, OpacityError};
pub use resize::ResizeHandle;
pub use rgb_color::{RgbColor, RgbColorError};
pub use rotation::{Rotation, RotationError};
pub use scroll::{ScrollAxis, ScrollBar};
pub use settings::COLOR_HISTORY_LIMIT;
pub use sheet::Sheet;
pub use sheet_actions::{DropSide, SheetOrder};
pub use sheet_size::{
    SHEET_SIZE_PRESETS, SheetSize, SheetSizeError, SheetSizePreset, SheetSizePresetKind,
};
pub use text_format::{TextAlign, TextFormat, WritingMode};
pub use text_object::TextObject;
pub use text_shadow::{ShadowBlur, ShadowBlurError, ShadowOffset, ShadowOffsetError, TextShadow};
pub use window_size::{WindowSize, WindowSizeError};
pub use zine_file::{
    MAX_SAVE_FILE_SIZE, ReadZineError, ZINE_EXTENSION, read_zine, read_zine_from, write_zine,
};
pub use zoom::{Zoom, fit_scale};
