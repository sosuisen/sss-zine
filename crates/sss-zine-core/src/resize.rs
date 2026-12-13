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

const MIN_SIZE: i64 = 10;

#[derive(Clone, Copy)]
enum Side {
    Start,
    Middle,
    End,
}

impl ResizeHandle {
    /// The eight handles. The handles on the corners come after the handles on the sides.
    pub const ALL: [Self; 8] = [
        Self::Top,
        Self::Right,
        Self::Bottom,
        Self::Left,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomRight,
        Self::BottomLeft,
    ];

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

    pub(crate) fn resized_keeping_ratio(
        self,
        handle: ResizeHandle,
        to: (f32, f32),
        ratio: (u32, u32),
    ) -> Self {
        let (horizontal, vertical) = (handle.horizontal(), handle.vertical());
        if matches!(horizontal, Side::Middle) || matches!(vertical, Side::Middle) {
            return self.resized(handle, to);
        }
        let reach_x = reach(self.x, self.width, horizontal, to.0);
        let reach_y = reach(self.y, self.height, vertical, to.1);
        let (ratio_x, ratio_y) = (f64::from(ratio.0), f64::from(ratio.1));
        let min_scale = (MIN_SIZE as f64 / ratio_x).max(MIN_SIZE as f64 / ratio_y);
        let scale = (reach_x / ratio_x).max(reach_y / ratio_y).max(min_scale);
        let width = scaled(ratio.0, scale);
        let height = scaled(ratio.1, scale);
        Self {
            x: placed(self.x, self.width, horizontal, width),
            y: placed(self.y, self.height, vertical, height),
            width,
            height,
        }
    }

    pub(crate) fn handle_point(self, handle: ResizeHandle) -> (f32, f32) {
        (
            along(self.x, self.width, handle.horizontal()),
            along(self.y, self.height, handle.vertical()),
        )
    }
}

fn along(start: i32, length: u32, side: Side) -> f32 {
    let part = match side {
        Side::Start => 0.,
        Side::Middle => 0.5,
        Side::End => 1.,
    };
    start as f32 + length as f32 * part
}

fn dragged(start: i32, length: u32, side: Side, to: f32) -> (i32, u32) {
    let to = i64::from(to.round() as i32);
    let end = i64::from(start) + i64::from(length);
    match side {
        Side::Start => {
            let length = length_between(to, end);
            let start = (end - i64::from(length)).clamp(i64::from(i32::MIN), i64::from(i32::MAX));
            (start as i32, length)
        }
        Side::Middle => (start, length),
        Side::End => (start, length_between(i64::from(start), to)),
    }
}

fn reach(start: i32, length: u32, side: Side, to: f32) -> f64 {
    let to = f64::from(to.round() as i32);
    let start = f64::from(start);
    match side {
        Side::End => to - start,
        Side::Start | Side::Middle => start + f64::from(length) - to,
    }
}

fn scaled(length: u32, scale: f64) -> u32 {
    (f64::from(length) * scale)
        .round()
        .clamp(MIN_SIZE as f64, f64::from(u32::MAX)) as u32
}

fn placed(start: i32, length: u32, side: Side, new_length: u32) -> i32 {
    match side {
        Side::End => start,
        Side::Start | Side::Middle => {
            (i64::from(start) + i64::from(length) - i64::from(new_length))
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
        }
    }
}

fn length_between(start: i64, end: i64) -> u32 {
    (end - start).clamp(MIN_SIZE, i64::from(u32::MAX)) as u32
}
