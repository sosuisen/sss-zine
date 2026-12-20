const PER_PIXEL: i64 = 100;

/// A length or a place on the sheet, in hundredths of a pixel (ADR 019).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hundredths(pub i64);

impl Hundredths {
    /// Makes the value of a whole number of pixels.
    pub const fn from_pixels(pixels: i64) -> Self {
        Self(pixels * PER_PIXEL)
    }

    /// Makes the value of a number of pixels, rounded to the nearest hundredth of a pixel.
    pub fn rounded(pixels: f64) -> Self {
        Self((pixels * PER_PIXEL as f64).round() as i64)
    }

    /// Returns the value in pixels.
    pub fn pixels(self) -> f64 {
        self.0 as f64 / PER_PIXEL as f64
    }
}
