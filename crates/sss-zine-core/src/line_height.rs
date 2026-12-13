use crate::digits::half_width_digits;

/// The height of the lines of a text object.
///
/// It is a whole number of percent of the font size, from [`LineHeight::MIN`] to
/// [`LineHeight::MAX`], or [`LineHeight::AUTO`]. A value outside this range cannot exist.
/// The default is [`LineHeight::AUTO`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LineHeight(Option<u32>);

/// The number is not a line height that the artist can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineHeightError;

impl LineHeight {
    /// The smallest line height in percent of the font size.
    pub const MIN: u32 = 50;

    /// The largest line height in percent of the font size.
    pub const MAX: u32 = 500;

    /// The line height that the font has. It is the default.
    pub const AUTO: Self = Self(None);

    /// Makes a line height from a number of percent of the font size.
    ///
    /// # Errors
    ///
    /// Returns [`LineHeightError`] when the number is outside the range.
    pub fn new(percent: u32) -> Result<Self, LineHeightError> {
        if (Self::MIN..=Self::MAX).contains(&percent) {
            Ok(Self(Some(percent)))
        } else {
            Err(LineHeightError)
        }
    }

    /// Makes a line height from the text of the line height field.
    ///
    /// Full-width digits are read as half-width digits. Empty text is [`LineHeight::AUTO`].
    ///
    /// # Errors
    ///
    /// Returns [`LineHeightError`] when the text has a character that is not a digit.
    /// Returns it also when the number is outside the range.
    pub fn parse(text: &str) -> Result<Self, LineHeightError> {
        if text.is_empty() {
            return Ok(Self::AUTO);
        }
        let percent = half_width_digits(text)
            .ok_or(LineHeightError)?
            .parse()
            .map_err(|_| LineHeightError)?;
        Self::new(percent)
    }

    /// Returns the line height in percent of the font size, or [`None`] for
    /// [`LineHeight::AUTO`].
    pub fn get(self) -> Option<u32> {
        self.0
    }
}
