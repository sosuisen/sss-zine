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
