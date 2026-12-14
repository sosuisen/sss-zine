/// A direction in which the view moves over the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollAxis {
    /// Left and right.
    Horizontal,
    /// Up and down.
    Vertical,
}

/// The part of the sheet that the view shows in one direction, in logical pixels.
///
/// The content is longer than the view, and the offset is from 0 to the difference of the two.
/// [`Model::scroll_bar`](crate::Model::scroll_bar) returns only such bars. The methods give
/// meaningless numbers for other values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollBar {
    /// The length of the range that the view can show: from where the sheet is 50 pixels in the
    /// view at one end to where it is 50 pixels in the view at the other end.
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

    /// Returns the distance that the view moves when the thumb moves by `thumb_move`.
    ///
    /// `track_length` is the length of the track. The distance is 0 when the thumb fills it.
    pub fn view_move(&self, track_length: f32, thumb_move: f32) -> f32 {
        let (_, length) = self.thumb(track_length);
        let travel = track_length - length;
        if travel <= 0. {
            return 0.;
        }
        thumb_move * (self.content_length - self.view_length) / travel
    }
}
