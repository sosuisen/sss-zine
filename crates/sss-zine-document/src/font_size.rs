use std::num::NonZeroU32;

use crate::digits::half_width_digits;

/// A font size that the artist can give to a text object, in pixels of the sheet.
///
/// It is a whole number from [`FontSize::MIN`] to [`FontSize::MAX`].
/// A value outside this range cannot exist. The default is 32.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSize(NonZeroU32);

/// The text or the number is not a font size that the artist can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSizeError;

impl FontSize {
    /// The smallest font size in pixels.
    pub const MIN: u32 = 1;

    /// The largest font size in pixels.
    pub const MAX: u32 = 10000;

    /// Makes a font size from a number of pixels of the sheet.
    ///
    /// # Errors
    ///
    /// Returns [`FontSizeError`] when the number is outside the range.
    pub fn new(size: u32) -> Result<Self, FontSizeError> {
        NonZeroU32::new(size)
            .filter(|size| (Self::MIN..=Self::MAX).contains(&size.get()))
            .map(Self)
            .ok_or(FontSizeError)
    }

    /// Makes a font size from the text of the font size field.
    ///
    /// Full-width digits are read as half-width digits.
    ///
    /// # Errors
    ///
    /// Returns [`FontSizeError`] when the text is empty or has a character that is not a
    /// digit. Returns it also when the number is outside the range.
    pub fn parse(text: &str) -> Result<Self, FontSizeError> {
        let digits = half_width_digits(text).ok_or(FontSizeError)?;
        Self::new(digits.parse().map_err(|_| FontSizeError)?)
    }

    /// Returns the size in pixels of the sheet.
    pub fn get(self) -> u32 {
        self.0.get()
    }
}

impl Default for FontSize {
    fn default() -> Self {
        const DEFAULT: NonZeroU32 = NonZeroU32::new(32).unwrap();
        Self(DEFAULT)
    }
}

impl From<FontSize> for NonZeroU32 {
    fn from(size: FontSize) -> Self {
        size.0
    }
}
