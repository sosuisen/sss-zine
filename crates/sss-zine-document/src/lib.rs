//! The document of sss-zine: the base sheet, the objects on it, and the content of a save file.
//!
//! This crate has only values and pure functions. It does not depend on the GUI library or on
//! the drawing library, and it does not touch the outside world.

mod background_image;
mod blend_mode;
mod digits;
mod drawing_object;
mod font_size;
mod frame;
mod hundredths;
mod image_object;
mod letter_spacing;
mod line_height;
mod object;
mod opacity;
mod rgb_color;
mod rotation;
mod sheet;
mod sheet_size;
mod text_format;
mod text_object;
mod text_shadow;
mod zine_file;

pub use background_image::{BackgroundFrame, BackgroundImage, BackgroundPlacement};
pub use blend_mode::BlendMode;
pub use drawing_object::DrawingObject;
pub use font_size::{FontSize, FontSizeError};
pub use frame::Frame;
pub use hundredths::Hundredths;
pub use image_object::{DecodedImage, ImageObject, ObjectId};
pub use letter_spacing::{LetterSpacing, LetterSpacingError};
pub use line_height::{LineHeight, LineHeightError};
pub use object::Object;
pub use opacity::{Opacity, OpacityError};
pub use rgb_color::{RgbColor, RgbColorError};
pub use rotation::{Rotation, RotationError};
pub use sheet::Sheet;
pub use sheet_size::{
    SHEET_SIZE_PRESETS, SheetSize, SheetSizeError, SheetSizePreset, SheetSizePresetKind,
};
pub use text_format::{TextAlign, TextFormat, WritingMode};
pub use text_object::TextObject;
pub use text_shadow::{ShadowBlur, ShadowBlurError, ShadowOffset, ShadowOffsetError, TextShadow};
pub use zine_file::{
    MAX_SAVE_FILE_SIZE, ReadZineError, ZINE_EXTENSION, read_zine, read_zine_from, write_zine,
};
