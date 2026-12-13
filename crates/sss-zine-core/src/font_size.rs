/// A font size that the artist can give to a text object, in pixels of the sheet.
///
/// It is a whole number from [`FontSize::MIN`] to [`FontSize::MAX`].
/// A value outside this range cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSize(u32);

/// The text is not a font size that the artist can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSizeError;

impl FontSize {
    /// The smallest font size in pixels.
    pub const MIN: u32 = 1;

    /// The largest font size in pixels.
    pub const MAX: u32 = 1000;

    /// Makes a font size from the text of the font size field.
    ///
    /// # Errors
    ///
    /// Returns [`FontSizeError`] when the text is empty or has a character that is not a
    /// digit. Returns it also when the number is outside the range.
    pub fn parse(text: &str) -> Result<Self, FontSizeError> {
        if !text.chars().all(|c| c.is_ascii_digit()) {
            return Err(FontSizeError);
        }
        let size = text.parse().map_err(|_| FontSizeError)?;
        if (Self::MIN..=Self::MAX).contains(&size) {
            Ok(Self(size))
        } else {
            Err(FontSizeError)
        }
    }

    /// Returns the size in pixels of the sheet.
    pub fn get(self) -> u32 {
        self.0
    }
}
