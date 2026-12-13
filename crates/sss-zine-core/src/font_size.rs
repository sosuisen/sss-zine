/// A font size that the artist can give to a text object, in pixels of the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSize(u32);

/// The text is not a font size that the artist can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSizeError;

impl FontSize {
    /// Makes a font size from the text of the font size field.
    ///
    /// # Errors
    ///
    /// Returns [`FontSizeError`] when the text is not a whole number.
    pub fn parse(text: &str) -> Result<Self, FontSizeError> {
        text.parse().map(Self).map_err(|_| FontSizeError)
    }

    /// Returns the size in pixels of the sheet.
    pub fn get(self) -> u32 {
        self.0
    }
}
