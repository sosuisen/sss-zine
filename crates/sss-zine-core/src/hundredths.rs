const PER_PIXEL: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Hundredths(pub(crate) i64);

impl Hundredths {
    pub(crate) const fn from_pixels(pixels: i64) -> Self {
        Self(pixels * PER_PIXEL)
    }

    pub(crate) fn rounded(pixels: f64) -> Self {
        Self((pixels * PER_PIXEL as f64).round() as i64)
    }

    pub(crate) fn pixels(self) -> f64 {
        self.0 as f64 / PER_PIXEL as f64
    }

    pub(crate) fn whole_pixels(self) -> i64 {
        self.0.div_euclid(PER_PIXEL)
    }
}
