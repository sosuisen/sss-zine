//! The number field with a slider of sss-zine and of the preview of drawing functions.
//!
//! [`NumberField`] shows an input with a ▼ button beside it. Pressing the button opens a slider
//! just below the field. The slider runs over a [`SliderRange`] and sends each value it is moved to.
//!
//! A window that must know about open sliders provides a [`SliderHost`] in the context.
//! Without one, the sliders tell nobody.

mod field;
mod host;
mod popup;
mod range;

use freya::prelude::Color;

pub use field::NumberField;
pub use host::SliderHost;
pub use range::SliderRange;

/// The color of the part of the slider bar left of the thumb.
///
/// The app also uses it as the color of the focus and of the selected things.
pub const FILL_COLOR: Color = Color::from_rgb(0, 120, 255);
