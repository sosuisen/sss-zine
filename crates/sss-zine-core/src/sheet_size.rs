//! The size of a base sheet.

use std::fmt;

/// The size of a base sheet in pixels.
///
/// Each side is from 1px to [`SheetSize::MAX_SIDE`]. A value outside this range cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetSize {
    width: u32,
    height: u32,
}

/// The text is not a sheet size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetSizeError;

impl fmt::Display for SheetSizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "each side of a sheet must be a whole number from 1 to {}",
            SheetSize::MAX_SIDE
        )
    }
}

impl std::error::Error for SheetSizeError {}

impl SheetSize {
    /// The largest side in pixels.
    ///
    /// Why not larger: the PNG of the sheet is drawn in memory, and a side of 16384px is
    /// already 1GB for a square sheet.
    pub const MAX_SIDE: u32 = 16384;

    /// Makes a sheet size from the width and the height in pixels.
    pub fn new(width: u32, height: u32) -> Result<Self, SheetSizeError> {
        Ok(Self {
            width: check_side(width)?,
            height: check_side(height)?,
        })
    }

    /// Makes a sheet size from the text of the width and the height in pixels.
    ///
    /// Spaces around the numbers are ignored.
    pub fn parse(width: &str, height: &str) -> Result<Self, SheetSizeError> {
        Ok(Self {
            width: parse_side(width)?,
            height: parse_side(height)?,
        })
    }

    /// The width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }
}

fn parse_side(text: &str) -> Result<u32, SheetSizeError> {
    let text = text.trim();
    // `u32::from_str` accepts a leading `+`. A side is digits only.
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(SheetSizeError);
    }
    check_side(text.parse::<u32>().map_err(|_| SheetSizeError)?)
}

fn check_side(side: u32) -> Result<u32, SheetSizeError> {
    if (1..=SheetSize::MAX_SIDE).contains(&side) {
        Ok(side)
    } else {
        Err(SheetSizeError)
    }
}

/// The size in the dialog at the first launch: 1200px x 1600px.
impl Default for SheetSize {
    fn default() -> Self {
        Self {
            width: 1200,
            height: 1600,
        }
    }
}
