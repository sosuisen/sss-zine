/// A direction in which the view moves over the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollAxis {
    /// Left and right.
    Horizontal,
    /// Up and down.
    Vertical,
}

/// The part of the sheet that the view shows in one direction, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollBar {
    /// The length of the sheet with the margin on both sides.
    pub content_length: f32,
    /// The length of the view.
    pub view_length: f32,
    /// How far the view is from the start of the content.
    pub offset: f32,
}

const MIN_THUMB_LENGTH: f32 = 20.;

impl ScrollBar {
    /// Returns the start and the length of the thumb in a track of the given length.
    ///
    /// The thumb is 20 pixels long at least, unless the track is shorter.
    pub fn thumb(&self, track_length: f32) -> (f32, f32) {
        let length = (track_length * self.view_length / self.content_length)
            .max(MIN_THUMB_LENGTH)
            .min(track_length);
        let start =
            self.offset / (self.content_length - self.view_length) * (track_length - length);
        (start, length)
    }
}
