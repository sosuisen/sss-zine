/// A dialog that floats over the sheet screen and that the artist moves by its title bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatingDialog {
    /// The dialog of the format of a text object.
    Format,
    /// The dialog of the options of a drawing object.
    DrawingOptions,
}

/// The place of a floating dialog in the window of the app in logical pixels.
///
/// It is the distance of the left top corner of the dialog from the left top corner of the
/// window. Each distance is a finite number that is not negative. A value outside this range
/// cannot exist.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogPosition {
    left: f32,
    top: f32,
}

/// The left or the top is not a distance of a dialog from a corner of the window.
///
/// A distance is a finite number that is not negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogPositionError;

impl DialogPosition {
    /// Makes a place from the left and the top in logical pixels.
    ///
    /// # Errors
    ///
    /// Returns [`DialogPositionError`] when a distance is not a finite number, or when it is
    /// negative.
    pub fn new(left: f32, top: f32) -> Result<Self, DialogPositionError> {
        Ok(Self {
            left: check_distance(left)?,
            top: check_distance(top)?,
        })
    }

    /// Returns the left in logical pixels.
    pub fn left(self) -> f32 {
        self.left
    }

    /// Returns the top in logical pixels.
    pub fn top(self) -> f32 {
        self.top
    }
}

fn check_distance(distance: f32) -> Result<f32, DialogPositionError> {
    if distance.is_finite() && distance >= 0. {
        Ok(distance)
    } else {
        Err(DialogPositionError)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct DialogPositions {
    pub(crate) format: Option<DialogPosition>,
    pub(crate) drawing_options: Option<DialogPosition>,
}

impl DialogPositions {
    pub(crate) fn of(self, dialog: FloatingDialog) -> Option<DialogPosition> {
        match dialog {
            FloatingDialog::Format => self.format,
            FloatingDialog::DrawingOptions => self.drawing_options,
        }
    }

    pub(crate) fn set(&mut self, dialog: FloatingDialog, position: DialogPosition) {
        match dialog {
            FloatingDialog::Format => self.format = Some(position),
            FloatingDialog::DrawingOptions => self.drawing_options = Some(position),
        }
    }
}
