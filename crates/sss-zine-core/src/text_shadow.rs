use std::ops::RangeInclusive;

use crate::RgbColor;

pub(crate) const OFFSET_RANGE: RangeInclusive<i32> = -100..=100;
pub(crate) const BLUR_RANGE: RangeInclusive<i32> = 0..=100;

/// The shadow drawn under the characters of a text object.
///
/// The offsets and the blur are percents of the font size, so the shadow keeps its look when
/// the font size changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextShadow {
    pub(crate) on: bool,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) blur: i32,
    pub(crate) color: RgbColor,
}

impl Default for TextShadow {
    fn default() -> Self {
        Self {
            on: false,
            x: 5,
            y: 5,
            blur: 5,
            color: RgbColor::new(0x99, 0x99, 0x99),
        }
    }
}

impl TextShadow {
    /// Returns whether the shadow is drawn.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Returns how far the shadow moves to the right, in percent of the font size.
    ///
    /// A negative value moves it to the left. It is from -100 to 100.
    pub fn x(&self) -> i32 {
        self.x
    }

    /// Returns how far the shadow moves down, in percent of the font size.
    ///
    /// A negative value moves it up. It is from -100 to 100.
    pub fn y(&self) -> i32 {
        self.y
    }

    /// Returns how much the shadow is blurred, in percent of the font size, from 0 to 100.
    pub fn blur(&self) -> u32 {
        self.blur.unsigned_abs()
    }

    /// Returns the color of the shadow.
    pub fn color(&self) -> RgbColor {
        self.color
    }
}

pub(crate) fn clamped(value: i32, range: &RangeInclusive<i32>) -> i32 {
    value.clamp(*range.start(), *range.end())
}

pub(crate) fn within(value: i64, range: &RangeInclusive<i32>) -> Option<i32> {
    i32::try_from(value)
        .ok()
        .filter(|value| range.contains(value))
}
