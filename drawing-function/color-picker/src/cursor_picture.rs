const SIDE: f64 = 32.;

/// The picture of a cursor, a square.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorPicture {
    /// The pixels in RGBA, row by row from the top, with alpha that is not premultiplied.
    pub pixels: Vec<u8>,
    /// The pixel that points, from the left and from the top.
    pub hot_spot: (u16, u16),
}

impl CursorPicture {
    /// Returns the side of the square in pixels on a display with `scale_factor`.
    ///
    /// macOS makes the cursor larger itself, and gets the same side on every display.
    #[must_use]
    pub fn side_at(scale_factor: f64) -> u16 {
        let scale_factor = if cfg!(target_os = "macos") {
            1.
        } else {
            scale_factor
        };
        (SIDE * scale_factor).round() as u16
    }
}
