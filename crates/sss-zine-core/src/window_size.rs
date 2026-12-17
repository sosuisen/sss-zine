/// The size of the window of the app in logical pixels.
///
/// A logical pixel is a pixel of the screen divided by the display scale.
/// Each side is a finite number larger than 0. A value outside this range cannot exist.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSize {
    width: f32,
    height: f32,
}

/// The width or the height is not a side of a window.
///
/// A side is a finite number larger than 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSizeError;

impl WindowSize {
    /// Makes a window size from the width and the height in logical pixels.
    ///
    /// # Errors
    ///
    /// Returns [`WindowSizeError`] when a side is not a finite number larger than 0.
    pub fn new(width: f32, height: f32) -> Result<Self, WindowSizeError> {
        Ok(Self {
            width: check_side(width)?,
            height: check_side(height)?,
        })
    }

    /// Returns the width in logical pixels.
    pub fn width(self) -> f32 {
        self.width
    }

    /// Returns the height in logical pixels.
    pub fn height(self) -> f32 {
        self.height
    }
}

fn check_side(side: f32) -> Result<f32, WindowSizeError> {
    if side.is_finite() && side > 0. {
        Ok(side)
    } else {
        Err(WindowSizeError)
    }
}
