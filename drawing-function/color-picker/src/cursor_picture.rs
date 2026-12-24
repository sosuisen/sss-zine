const SIDE_IN_PIXELS: f64 = 32.;
const SIDE_IN_POINTS: u16 = 16;

/// The picture of a cursor, a square.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorPicture {
    /// The pixels in RGBA, row by row from the top, with alpha that is not premultiplied.
    pub pixels: Vec<u8>,
    /// The pixel that points, from the left and from the top.
    pub hot_spot: (u16, u16),
}

/// The unit in which the window takes the side of the picture of a cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorUnit {
    /// One pixel of the picture is one point of the screen, as on macOS.
    Point,
    /// One pixel of the picture is one pixel of the screen.
    Pixel,
}

impl CursorUnit {
    /// Returns the unit of the windows of this OS.
    #[must_use]
    pub fn of_os() -> Self {
        if cfg!(target_os = "macos") {
            Self::Point
        } else {
            Self::Pixel
        }
    }
}

impl CursorPicture {
    /// Returns the side of the square in pixels on a display with `scale_factor`, for a
    /// window that takes the side in `unit`.
    #[must_use]
    pub fn side_at(scale_factor: f64, unit: CursorUnit) -> u16 {
        match unit {
            CursorUnit::Point => SIDE_IN_POINTS,
            CursorUnit::Pixel => (SIDE_IN_PIXELS * scale_factor).round() as u16,
        }
    }
}
