/// A handle on the frame of the selected text object.
///
/// The artist drags it to change the width and the height of the text object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeHandle {
    /// The handle on the top left corner.
    TopLeft,
    /// The handle on the middle of the top side.
    Top,
    /// The handle on the top right corner.
    TopRight,
    /// The handle on the middle of the right side.
    Right,
    /// The handle on the bottom right corner.
    BottomRight,
    /// The handle on the middle of the bottom side.
    Bottom,
    /// The handle on the bottom left corner.
    BottomLeft,
    /// The handle on the middle of the left side.
    Left,
}
