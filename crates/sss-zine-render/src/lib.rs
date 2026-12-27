//! Draws the base sheet and the objects of sss-zine with Skia (ADR 022).
//!
//! # For another app
//!
//! [`render_png`] and [`render_pdf`] are the entry points. Give [`render_png`] the path of a
//! `.zine` file and a scale, and it
//! returns a [`Rendered`] value: the bytes of the PNG, its width and height in pixels, and
//! the names of the fonts that this machine does not have. A scale of 1 gives the pixel size
//! of the sheet. For example, `render_png(Path::new("sample.zine"), 2.0)` returns a PNG that
//! is twice as wide and twice as high as the sheet. It fails with a [`RenderError`].
//!
//! [`render_pdf`] takes the same path and returns a [`RenderedPdf`] value: the bytes of a PDF
//! of one page, with its texts as text, and the names of the fonts that this machine does not
//! have. It fails with a [`RenderError`] when it cannot read the file.
//!
//! [`render_sheet_png`] and [`render_sheet_pdf`] do the same for a sheet that is already in
//! memory.
//!
//! These functions are safe to call on any thread. They need no plugin, because a drawing
//! object is drawn from the SVG in the file. Depend on this crate and on `sss-zine-document`
//! by path. An app that also uses Freya must use the same version of Freya as sss-zine,
//! so that it has only one Skia.
//!
//! # For the screen of sss-zine
//!
//! [`draw_object`] draws one object on a Skia canvas, and [`draw_sheet`] draws a sheet with
//! all its objects. Both take the values of `sss-zine-document` and a [`Resources`] value.
//! The screen, the PNG and the PDF draw with the same functions, so they look the same.
//!
//! These functions have a rule that the compiler does not check: the canvas must finish
//! drawing before the [`Resources`] value is dropped. Another app should call [`render_png`] or
//! [`render_pdf`], which keep this rule by themselves.
//!
//! This crate depends on Skia, but not on the GUI library.

mod cursor;
mod drawings;
mod geometry;
mod horizontal;
mod images;
mod line_break;
mod links;
mod object;
mod orientation;
mod pdf;
mod png;
mod resources;
mod shaping;
mod text;
mod vertical;
mod vertical_shaping;

pub use cursor::rotate_cursor_pixels;
#[cfg(feature = "testing")]
pub use drawings::{bitmap_draws, bitmap_pixels, direct_paints, svg_reads};
pub use geometry::{Caret, Geometry};
pub use object::{draw_object, draw_sheet};
pub use pdf::{RenderedPdf, render_pdf, render_sheet_pdf};
pub use png::{MAX_PNG_SIDE, RenderError, Rendered, render_png, render_sheet_png};
pub use resources::Resources;
pub use text::TextLayout;
