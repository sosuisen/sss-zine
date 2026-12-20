use crate::hundredths::Hundredths;

/// The box of an object on the sheet, before the object turns by its angle (ADR 019).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    /// The left edge from the left edge of the sheet. It can be negative.
    pub x: Hundredths,
    /// The top edge from the top edge of the sheet. It can be negative.
    pub y: Hundredths,
    /// The width.
    pub width: Hundredths,
    /// The height.
    pub height: Hundredths,
}

impl Frame {
    /// The largest width and the largest height.
    pub const MAX_SIZE: Hundredths = Hundredths::from_pixels(u32::MAX as i64);

    /// The smallest left edge and the smallest top edge.
    pub const MIN_PLACE: Hundredths = Hundredths::from_pixels(i32::MIN as i64);

    /// The largest left edge and the largest top edge.
    pub const MAX_PLACE: Hundredths = Hundredths::from_pixels(i32::MAX as i64);

    /// Makes a frame from whole numbers of pixels of the sheet.
    pub fn whole(x: i64, y: i64, width: i64, height: i64) -> Self {
        Self {
            x: Hundredths::from_pixels(x),
            y: Hundredths::from_pixels(y),
            width: Hundredths::from_pixels(width),
            height: Hundredths::from_pixels(height),
        }
    }
}
