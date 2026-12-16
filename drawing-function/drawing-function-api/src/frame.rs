use crate::limits;

/// The size of a frame: the rectangle that a host draws the SVG of `draw` in.
///
/// Its width and its height are always finite numbers from [`limits::FRAME_SIZE_MIN`] to
/// [`limits::FRAME_SIZE_MAX`]. They may have fractions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameSize {
    width: f64,
    height: f64,
}

impl FrameSize {
    /// Returns the frame size of `width` and `height`.
    ///
    /// Returns `None` when one of them is outside the range of a frame, or is not a number.
    #[must_use]
    pub fn new(width: f64, height: f64) -> Option<Self> {
        let range = limits::FRAME_SIZE_MIN..=limits::FRAME_SIZE_MAX;
        (range.contains(&width) && range.contains(&height)).then_some(Self { width, height })
    }

    /// Returns the width.
    #[must_use]
    pub fn width(&self) -> f64 {
        self.width
    }

    /// Returns the height.
    #[must_use]
    pub fn height(&self) -> f64 {
        self.height
    }

    /// Returns the width divided by the height.
    #[must_use]
    pub fn aspect_ratio(&self) -> f64 {
        self.width / self.height
    }
}
