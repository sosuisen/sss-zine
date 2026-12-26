//! The limits of the API. They are the same in every host.

/// The fuel of one call of `usage` or `draw`.
pub const FUEL: u64 = 100_000_000;
/// The bytes of memory of one call of `usage` or `draw`.
pub const MEMORY_BYTES: usize = 64 * 1024 * 1024;
/// The bytes of the SVG that `draw` returns.
pub const SVG_BYTES: usize = 1024 * 1024;
/// The depth of the elements of the SVG. The root element is at depth 1.
pub const SVG_DEPTH: usize = 100;
/// The number of the fields of one drawing function.
pub const FIELDS: usize = 64;
/// The number of the items of one choice field.
pub const CHOICE_ITEMS: usize = 256;
/// The bytes of a name, a choice value, a language tag, or the text of a label or a message
/// in one language.
pub const TEXT_BYTES: usize = 1024;
/// The number of the texts of one label or one message, one for each language.
pub const TEXTS: usize = 16;
/// The drawing amount of the SVG that `draw` returns: an estimate of the time to draw it, in
/// plain elements.
pub const SVG_DRAWING: u32 = 100_000;
/// The weight of a reference to a `<clipPath>`: the amount of the clip path is multiplied by it.
pub const SVG_CLIP_PATH_WEIGHT: u32 = 40;
/// The weight of a reference to a `<mask>`: it is added to the amount of the mask.
pub const SVG_MASK_WEIGHT: u32 = 1000;
/// The weight of a reference to a `<filter>`: it is added to the amount of the filter.
pub const SVG_FILTER_WEIGHT: u32 = 1000;
/// The weight of an embedded image: the pixels that one plain element weighs. The amount of an
/// image is its pixels divided by it, rounded up.
pub const SVG_IMAGE_WEIGHT: u32 = 400;
/// The smallest width and the smallest height of a frame, in pixels of the sheet.
pub const FRAME_SIZE_MIN: f64 = 1.;
/// The largest width and the largest height of a frame, in pixels of the sheet.
pub const FRAME_SIZE_MAX: f64 = 16384.;
/// The bytes of a namespace.
pub const NAMESPACE_BYTES: usize = 39;
