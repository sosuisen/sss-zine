use crate::digits::half_width_digits;

/// The space that the artist adds between the characters of a text object.
///
/// It is a whole number of percent of the font size, from [`LetterSpacing::MIN`] to
/// [`LetterSpacing::MAX`]. A value outside this range cannot exist. The default is 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LetterSpacing(i32);

/// The number is not a letter spacing that the artist can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LetterSpacingError;

impl LetterSpacing {
    /// The smallest letter spacing in percent of the font size.
    pub const MIN: i32 = -50;

    /// The largest letter spacing in percent of the font size.
    pub const MAX: i32 = 200;

    /// Makes a letter spacing from a number of percent of the font size.
    ///
    /// # Errors
    ///
    /// Returns [`LetterSpacingError`] when the number is outside the range.
    pub fn new(percent: i32) -> Result<Self, LetterSpacingError> {
        if (Self::MIN..=Self::MAX).contains(&percent) {
            Ok(Self(percent))
        } else {
            Err(LetterSpacingError)
        }
    }

    /// Makes a letter spacing from the text of the letter spacing field.
    ///
    /// Full-width digits are read as half-width digits. A minus sign can be half-width or
    /// full-width.
    ///
    /// # Errors
    ///
    /// Returns [`LetterSpacingError`] when the text is empty or has a character that is not
    /// a digit, except for the minus sign at the start. Returns it also when the number is
    /// outside the range.
    pub fn parse(text: &str) -> Result<Self, LetterSpacingError> {
        let (sign, digits) = match text.strip_prefix(['-', '－']) {
            Some(digits) => (-1, digits),
            None => (1, text),
        };
        let magnitude: i32 = half_width_digits(digits)
            .ok_or(LetterSpacingError)?
            .parse()
            .map_err(|_| LetterSpacingError)?;
        Self::new(sign * magnitude)
    }

    /// Returns the letter spacing in percent of the font size.
    pub fn get(self) -> i32 {
        self.0
    }
}
