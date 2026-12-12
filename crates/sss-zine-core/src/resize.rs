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

#[derive(Clone, Copy)]
enum Side {
    Start,
    Middle,
    End,
}

impl ResizeHandle {
    fn horizontal(self) -> Side {
        match self {
            Self::TopLeft | Self::Left | Self::BottomLeft => Side::Start,
            Self::Top | Self::Bottom => Side::Middle,
            Self::TopRight | Self::Right | Self::BottomRight => Side::End,
        }
    }

    fn vertical(self) -> Side {
        match self {
            Self::TopLeft | Self::Top | Self::TopRight => Side::Start,
            Self::Left | Self::Right => Side::Middle,
            Self::BottomLeft | Self::Bottom | Self::BottomRight => Side::End,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Frame {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Frame {
    pub(crate) fn resized(self, handle: ResizeHandle, to: (f32, f32)) -> Self {
        let (x, width) = dragged(self.x, self.width, handle.horizontal(), to.0);
        let (y, height) = dragged(self.y, self.height, handle.vertical(), to.1);
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

fn dragged(start: i32, length: u32, side: Side, to: f32) -> (i32, u32) {
    let to = to as i32;
    match side {
        Side::Start => (to, (start + length as i32 - to) as u32),
        Side::Middle => (start, length),
        Side::End => (start, (to - start) as u32),
    }
}
