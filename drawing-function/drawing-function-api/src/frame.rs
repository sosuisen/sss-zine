use crate::limits;

/// The size of a frame: the rectangle that a host draws the SVG of `draw` in.
///
/// Its width and its height are always from [`limits::FRAME_SIZE_MIN`] to
/// [`limits::FRAME_SIZE_MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FrameSize {
    width: u32,
    height: u32,
}

impl FrameSize {
    /// Returns the frame size of `width` and `height`.
    ///
    /// Returns `None` when one of them is outside the range of a frame.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Option<Self> {
        let range = limits::FRAME_SIZE_MIN..=limits::FRAME_SIZE_MAX;
        (range.contains(&width) && range.contains(&height)).then_some(Self { width, height })
    }

    /// Returns the width.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Returns the width divided by the height.
    #[must_use]
    pub fn aspect_ratio(&self) -> f64 {
        f64::from(self.width) / f64::from(self.height)
    }
}
