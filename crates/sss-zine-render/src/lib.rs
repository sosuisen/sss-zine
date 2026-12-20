//! Draws the base sheet and the objects of sss-zine on a Skia canvas (ADR 022).
//!
//! [`draw_object`] draws one object, and [`draw_sheet`] draws a sheet with all its objects.
//! Both take the values of `sss-zine-document` and a [`Resources`] value.
//! The screen and the PNG export draw with the same functions, so they look the same.
//!
//! This crate depends on Skia, but not on the GUI library.

mod drawings;
mod images;
mod object;
mod png;
mod resources;
mod text;
pub mod vertical;
mod vertical_shaping;

#[cfg(feature = "testing")]
pub use drawings::{bitmap_draws, direct_paints, svg_reads};
pub use object::{draw_object, draw_sheet};
pub use png::{MAX_PNG_SIDE, RenderError, Rendered, render_png, render_sheet_png};
pub use resources::Resources;
pub use text::TextLayout;
