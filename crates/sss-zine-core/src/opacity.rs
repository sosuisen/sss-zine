use crate::digits::half_width_digits;

/// How much an object hides what is under it, in percent.
///
/// It is a whole number from [`Opacity::MIN`] to [`Opacity::MAX`].
/// 100 hides it fully, and 0 does not show the object.
/// A value outside this range cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opacity(u32);

/// The value is not an opacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpacityError;

impl Opacity {
    /// The smallest opacity in percent.
    pub const MIN: u32 = 0;

    /// The largest opacity in percent.
    pub const MAX: u32 = 100;

    /// The opacity of an object that hides what is under it fully.
    pub const FULL: Self = Self(Self::MAX);

    /// Makes an opacity from a number in percent.
    ///
    /// # Errors
    ///
    /// Returns [`OpacityError`] when the number is outside the range.
    pub fn new(percent: u32) -> Result<Self, OpacityError> {
        if (Self::MIN..=Self::MAX).contains(&percent) {
            Ok(Self(percent))
        } else {
            Err(OpacityError)
        }
    }

    /// Makes an opacity from the text of the opacity field.
    ///
    /// Full-width digits are read as half-width digits.
    ///
    /// # Errors
    ///
    /// Returns [`OpacityError`] when the text is empty or has a character that is not a
    /// digit. Returns it also when the number is outside the range.
    pub fn parse(text: &str) -> Result<Self, OpacityError> {
        let digits = half_width_digits(text).ok_or(OpacityError)?;
        Self::new(digits.parse().map_err(|_| OpacityError)?)
    }

    /// Returns the opacity in percent.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl Default for Opacity {
    fn default() -> Self {
        Self::FULL
    }
}
