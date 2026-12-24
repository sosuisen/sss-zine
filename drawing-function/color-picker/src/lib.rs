//! The color picker of sss-zine and of the preview of drawing functions.
//!
//! [`ColorPanel`] is a swatch of a color. Pressing the swatch opens a panel to pick a color.
//! The panel has an area of saturation and value, a bar of hues, the fields of the channels,
//! a field of the color code, an eyedropper button and the color history.
//!
//! The panel reads the color history from the [`ColorHistory`] of the context.
//! The eyedropper button works only when an [`Eyedropper`] is in the context.
//! Without one, the button is disabled.
//! The area of saturation and value shows the [`EyedropperCursor`] of the window.
//!
//! The panel picks opaque colors.

mod cursor_picture;
mod eyedropper;
mod eyedropper_cursor;
mod hex;
mod history;
mod hover;
mod hsv;
mod keys;
mod mouse_focus;
mod open_panels;
mod panel;
mod shown_text;
mod text_field;
mod texts;
mod window_cursor;

pub use cursor_picture::{CursorPicture, CursorUnit};
pub use eyedropper::Eyedropper;
pub use eyedropper_cursor::{EyedropperCursor, eyedropper_cursor_picture, with_eyedropper_cursor};
pub use history::{ColorHistory, HISTORY_LIMIT};
pub use hover::{HoverLook, Hoverable, lighter, pointed_button};
pub use hsv::Hsv;
pub use keys::{editor_key, history_letter, is_field_key, is_save_key};
pub use mouse_focus::let_go_after_a_mouse_press;
pub use open_panels::OpenColorPanels;
pub use panel::{ColorFocuses, ColorPanel};
pub use shown_text::use_shown_text;
pub use text_field::TextField;
pub use texts::ColorPickerTexts;
pub use window_cursor::WindowCursor;
