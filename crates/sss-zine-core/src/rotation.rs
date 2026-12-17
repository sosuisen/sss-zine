/// The angle of an object, in tenths of a degree. Clockwise is positive.
///
/// It is a whole number larger than [`Rotation::MIN`] and up to [`Rotation::MAX`].
/// A value outside this range cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rotation(i32);

/// The value is not a rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RotationError;

impl Rotation {
    /// The angle in tenths of a degree that is the same as [`Rotation::MAX`].
    pub const MIN: i32 = -1800;

    /// The largest angle in tenths of a degree.
    pub const MAX: i32 = 1800;

    /// The angle of an object that is not turned.
    pub const ZERO: Self = Self(0);

    /// Makes a rotation from a number of tenths of a degree.
    ///
    /// [`Rotation::MIN`] makes [`Rotation::MAX`], because they point the same way.
    ///
    /// # Errors
    ///
    /// Returns [`RotationError`] when the number is below [`Rotation::MIN`] or above
    /// [`Rotation::MAX`].
    pub fn new(tenths: i32) -> Result<Self, RotationError> {
        if tenths == Self::MIN {
            return Ok(Self(Self::MAX));
        }
        if !(Self::MIN..=Self::MAX).contains(&tenths) {
            return Err(RotationError);
        }
        Ok(Self(tenths))
    }

    pub(crate) fn from_degrees(degrees: f64) -> Result<Self, RotationError> {
        let tenths = (degrees * 10.).round();
        if tenths / 10. != degrees
            || !(f64::from(Self::MIN)..=f64::from(Self::MAX)).contains(&tenths)
        {
            return Err(RotationError);
        }
        Self::new(tenths as i32)
    }

    pub(crate) fn nearest(degrees: f64, step: i32) -> Self {
        let steps = (degrees.rem_euclid(360.) * 10. / f64::from(step)).round() as i32;
        let turn = 3600;
        Self::new((steps * step - Self::MIN).rem_euclid(turn) + Self::MIN)
            .expect("contract: a wrapped angle is in its range")
    }

    /// Returns the angle in tenths of a degree.
    pub fn tenths(self) -> i32 {
        self.0
    }

    /// Returns the angle in degrees.
    pub fn degrees(self) -> f64 {
        f64::from(self.0) / 10.
    }
}
