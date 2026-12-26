//! The types and the pure checks of the `sosuisha:drawing-function` API.
//!
//! A host uses this crate to check what a plugin returned, and to build the values
//! that it passes to the plugin. The crate runs no plugin and draws nothing.
//! The rules are written in `docs/drawing-function-api.md`.

mod amount;
mod field;
mod frame;
mod image;
pub mod limits;
mod localized;
mod namespace;
mod svg;
mod usage;

/// The version of the drawing function API that this crate describes.
pub const API_VERSION: u32 = 1;

pub use field::{
    Argument, ChoiceItem, Field, FieldType, SliderSpan, UsageInfo, ValidationError, Value,
};
pub use frame::FrameSize;
pub use localized::{Localized, localized_text};
pub use namespace::is_namespace;
pub use svg::{CheckedSvg, SvgProblem, SvgSize, check_svg, check_svg_limits};
pub use usage::{UsageProblem, check_usage};
