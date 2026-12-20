use crate::{
    RgbColor,
    digits::{half_width_digits, signed_whole_number},
};

/// The shadow drawn under the characters of a text object.
///
/// The offsets and the blur are percents of the font size, so the shadow keeps its look when
/// the font size changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextShadow {
    pub(crate) on: bool,
    pub(crate) x: ShadowOffset,
    pub(crate) y: ShadowOffset,
    pub(crate) blur: ShadowBlur,
    pub(crate) color: RgbColor,
}

impl Default for TextShadow {
    fn default() -> Self {
        Self {
            on: false,
            x: ShadowOffset::default(),
            y: ShadowOffset::default(),
            blur: ShadowBlur::default(),
            color: RgbColor::new(0x99, 0x99, 0x99),
        }
    }
}

impl TextShadow {
    /// Makes a shadow from its parts.
    pub fn new(
        on: bool,
        x: ShadowOffset,
        y: ShadowOffset,
        blur: ShadowBlur,
        color: RgbColor,
    ) -> Self {
        Self {
            on,
            x,
            y,
            blur,
            color,
        }
    }

    /// Sets whether the shadow is drawn.
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
    }

    /// Sets how far the shadow moves to the right.
    pub fn set_x(&mut self, x: ShadowOffset) {
        self.x = x;
    }

    /// Sets how far the shadow moves down.
    pub fn set_y(&mut self, y: ShadowOffset) {
        self.y = y;
    }

    /// Sets how much the shadow is blurred.
    pub fn set_blur(&mut self, blur: ShadowBlur) {
        self.blur = blur;
    }

    /// Sets the color of the shadow.
    pub fn set_color(&mut self, color: RgbColor) {
        self.color = color;
    }

    /// Returns whether the shadow is drawn.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Returns how far the shadow moves to the right.
    ///
    /// A negative value moves it to the left.
    pub fn x(&self) -> ShadowOffset {
        self.x
    }

    /// Returns how far the shadow moves down.
    ///
    /// A negative value moves it up.
    pub fn y(&self) -> ShadowOffset {
        self.y
    }

    /// Returns how much the shadow is blurred.
    pub fn blur(&self) -> ShadowBlur {
        self.blur
    }

    /// Returns the color of the shadow.
    pub fn color(&self) -> RgbColor {
        self.color
    }
}

/// How far the shadow of a text object moves to the right or down.
///
/// It is a whole number of percent of the font size, from [`ShadowOffset::MIN`] to
/// [`ShadowOffset::MAX`]. A value outside this range cannot exist. The default is 5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowOffset(i32);

/// The number is not a shadow offset that the artist can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowOffsetError;

impl Default for ShadowOffset {
    fn default() -> Self {
        Self(5)
    }
}

impl ShadowOffset {
    /// The smallest offset in percent of the font size.
    pub const MIN: i32 = -100;

    /// The largest offset in percent of the font size.
    pub const MAX: i32 = 100;

    /// Makes a shadow offset from a number of percent of the font size.
    ///
    /// # Errors
    ///
    /// Returns [`ShadowOffsetError`] when the number is outside the range.
    pub fn new(percent: i32) -> Result<Self, ShadowOffsetError> {
        if (Self::MIN..=Self::MAX).contains(&percent) {
            Ok(Self(percent))
        } else {
            Err(ShadowOffsetError)
        }
    }

    /// Makes a shadow offset from the text of a shadow offset field.
    ///
    /// Full-width digits are read as half-width digits. A minus sign can be half-width or
    /// full-width.
    ///
    /// # Errors
    ///
    /// Returns [`ShadowOffsetError`] when the text is empty or has a character that is not
    /// a digit, except for the minus sign at the start. Returns it also when the number is
    /// outside the range.
    pub fn parse(text: &str) -> Result<Self, ShadowOffsetError> {
        Self::new(signed_whole_number(text).ok_or(ShadowOffsetError)?)
    }

    /// Returns the offset in percent of the font size.
    pub fn get(self) -> i32 {
        self.0
    }
}

/// How much the shadow of a text object is blurred.
///
/// It is a whole number of percent of the font size, from [`ShadowBlur::MIN`] to
/// [`ShadowBlur::MAX`]. A value outside this range cannot exist. The default is 5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowBlur(u32);

/// The number is not a shadow blur that the artist can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowBlurError;

impl Default for ShadowBlur {
    fn default() -> Self {
        Self(5)
    }
}

impl ShadowBlur {
    /// The smallest blur in percent of the font size.
    pub const MIN: u32 = 0;

    /// The largest blur in percent of the font size.
    pub const MAX: u32 = 100;

    /// Makes a shadow blur from a number of percent of the font size.
    ///
    /// # Errors
    ///
    /// Returns [`ShadowBlurError`] when the number is above the range.
    pub fn new(percent: u32) -> Result<Self, ShadowBlurError> {
        if percent <= Self::MAX {
            Ok(Self(percent))
        } else {
            Err(ShadowBlurError)
        }
    }

    /// Makes a shadow blur from the text of the shadow blur field.
    ///
    /// Full-width digits are read as half-width digits.
    ///
    /// # Errors
    ///
    /// Returns [`ShadowBlurError`] when the text is empty or has a character that is not
    /// a digit. Returns it also when the number is outside the range.
    pub fn parse(text: &str) -> Result<Self, ShadowBlurError> {
        let percent = half_width_digits(text)
            .ok_or(ShadowBlurError)?
            .parse()
            .map_err(|_| ShadowBlurError)?;
        Self::new(percent)
    }

    /// Returns the blur in percent of the font size.
    pub fn get(self) -> u32 {
        self.0
    }
}
