use crate::hundredths::Hundredths;

/// A handle on the frame of the selected object.
///
/// The artist drags it to change the width and the height of the object.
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

const MIN_SIZE: Hundredths = Hundredths::from_pixels(10);
pub(crate) const MAX_SIZE: Hundredths = Hundredths::from_pixels(u32::MAX as i64);
pub(crate) const MIN_PLACE: Hundredths = Hundredths::from_pixels(i32::MIN as i64);
pub(crate) const MAX_PLACE: Hundredths = Hundredths::from_pixels(i32::MAX as i64);

#[derive(Clone, Copy)]
enum Side {
    Start,
    Middle,
    End,
}

impl Side {
    fn sign(self) -> f64 {
        match self {
            Self::Start => -1.,
            Self::Middle => 0.,
            Self::End => 1.,
        }
    }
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

    pub(crate) fn opposite(self) -> Self {
        match self {
            Self::TopLeft => Self::BottomRight,
            Self::Top => Self::Bottom,
            Self::TopRight => Self::BottomLeft,
            Self::Right => Self::Left,
            Self::BottomRight => Self::TopLeft,
            Self::Bottom => Self::Top,
            Self::BottomLeft => Self::TopRight,
            Self::Left => Self::Right,
        }
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Frame {
    pub(crate) x: Hundredths,
    pub(crate) y: Hundredths,
    pub(crate) width: Hundredths,
    pub(crate) height: Hundredths,
}

impl Frame {
    pub(crate) fn whole(x: i64, y: i64, width: i64, height: i64) -> Self {
        Self {
            x: Hundredths::from_pixels(x),
            y: Hundredths::from_pixels(y),
            width: Hundredths::from_pixels(width),
            height: Hundredths::from_pixels(height),
        }
    }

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

    pub(crate) fn resized_turned(
        self,
        handle: ResizeHandle,
        to: (f32, f32),
        fixed: (f64, f64),
        degrees: f64,
    ) -> Self {
        let (across, down) = reach_along(to, fixed, degrees);
        let width = turned_length(self.width, handle.horizontal(), across);
        let height = turned_length(self.height, handle.vertical(), down);
        placed_turned(handle, fixed, degrees, (width, height))
    }

    pub(crate) fn resized_turned_keeping_ratio(
        self,
        handle: ResizeHandle,
        to: (f32, f32),
        fixed: (f64, f64),
        degrees: f64,
        ratio: (f64, f64),
    ) -> Self {
        let (horizontal, vertical) = (handle.horizontal(), handle.vertical());
        if matches!(horizontal, Side::Middle) || matches!(vertical, Side::Middle) {
            return self.resized_turned(handle, to, fixed, degrees);
        }
        let (across, down) = reach_along(to, fixed, degrees);
        let (ratio_x, ratio_y) = ratio;
        let min_size = MIN_SIZE.pixels();
        let min_scale = (min_size / ratio_x).max(min_size / ratio_y).min(1.);
        let scale = (horizontal.sign() * across / ratio_x)
            .max(vertical.sign() * down / ratio_y)
            .max(min_scale);
        let size = (scaled(ratio_x, scale), scaled(ratio_y, scale));
        placed_turned(handle, fixed, degrees, size)
    }

    pub(crate) fn resized_keeping_ratio(
        self,
        handle: ResizeHandle,
        to: (f32, f32),
        ratio: (f64, f64),
    ) -> Self {
        let (horizontal, vertical) = (handle.horizontal(), handle.vertical());
        if matches!(horizontal, Side::Middle) || matches!(vertical, Side::Middle) {
            return self.resized(handle, to);
        }
        let reach_x = reach(self.x, self.width, horizontal, to.0);
        let reach_y = reach(self.y, self.height, vertical, to.1);
        let (ratio_x, ratio_y) = ratio;
        let min_size = MIN_SIZE.pixels();
        let min_scale = (min_size / ratio_x).max(min_size / ratio_y).min(1.);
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
        let (x, y) = self.point_of(handle);
        (x as f32, y as f32)
    }

    pub(crate) fn point_of(self, handle: ResizeHandle) -> (f64, f64) {
        (
            along(self.x, self.width, handle.horizontal()),
            along(self.y, self.height, handle.vertical()),
        )
    }

    pub(crate) fn dragged_to(self, x: f32, y: f32) -> Self {
        self.moved_to(step(self.x, x), step(self.y, y))
    }

    pub(crate) fn moved_to(self, x: Hundredths, y: Hundredths) -> Self {
        Self {
            x: place(x.0),
            y: place(y.0),
            ..self
        }
    }
}

fn along(start: Hundredths, length: Hundredths, side: Side) -> f64 {
    let part = match side {
        Side::Start => 0.,
        Side::Middle => 0.5,
        Side::End => 1.,
    };
    start.pixels() + length.pixels() * part
}

fn step(from: Hundredths, to: f32) -> Hundredths {
    let fraction = Hundredths(from.0.rem_euclid(Hundredths::from_pixels(1).0));
    let whole =
        Hundredths::from_pixels(i64::from((f64::from(to) - fraction.pixels()).round() as i32));
    Hundredths(whole.0 + fraction.0)
}

fn place_of(to: f32) -> f64 {
    f64::from(to).clamp(MIN_PLACE.pixels(), MAX_PLACE.pixels())
}

fn pointer(to: f32) -> Hundredths {
    Hundredths::rounded(f64::from(to)).clamp(MIN_PLACE, MAX_PLACE)
}

fn dragged(start: Hundredths, length: Hundredths, side: Side, to: f32) -> (Hundredths, Hundredths) {
    let to = pointer(to);
    let end = start.0 + length.0;
    match side {
        Side::Start => {
            let length = length_between(to.0, end);
            (place(end - length.0), length)
        }
        Side::Middle => (start, length),
        Side::End => (start, length_between(start.0, to.0)),
    }
}

fn reach_along(to: (f32, f32), fixed: (f64, f64), degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (dx, dy) = (place_of(to.0) - fixed.0, place_of(to.1) - fixed.1);
    (dx * cos + dy * sin, dy * cos - dx * sin)
}

fn placed_turned(
    handle: ResizeHandle,
    fixed: (f64, f64),
    degrees: f64,
    (width, height): (Hundredths, Hundredths),
) -> Frame {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let across = handle.horizontal().sign() * width.pixels() / 2.;
    let down = handle.vertical().sign() * height.pixels() / 2.;
    let center = (
        fixed.0 + across * cos - down * sin,
        fixed.1 + across * sin + down * cos,
    );
    Frame {
        x: place(Hundredths::rounded(center.0 - width.pixels() / 2.).0),
        y: place(Hundredths::rounded(center.1 - height.pixels() / 2.).0),
        width,
        height,
    }
}

fn turned_length(length: Hundredths, side: Side, reach: f64) -> Hundredths {
    match side {
        Side::Middle => length,
        Side::Start | Side::End => {
            Hundredths::rounded(side.sign() * reach).clamp(MIN_SIZE, MAX_SIZE)
        }
    }
}

fn reach(start: Hundredths, length: Hundredths, side: Side, to: f32) -> f64 {
    let to = pointer(to).pixels();
    match side {
        Side::End => to - start.pixels(),
        Side::Start | Side::Middle => start.pixels() + length.pixels() - to,
    }
}

fn scaled(length: f64, scale: f64) -> Hundredths {
    Hundredths::rounded(length * scale).clamp(Hundredths(0), MAX_SIZE)
}

fn placed(start: Hundredths, length: Hundredths, side: Side, new_length: Hundredths) -> Hundredths {
    match side {
        Side::End => start,
        Side::Start | Side::Middle => place(start.0 + length.0 - new_length.0),
    }
}

fn place(hundredths: i64) -> Hundredths {
    Hundredths(hundredths).clamp(MIN_PLACE, MAX_PLACE)
}

fn length_between(start: i64, end: i64) -> Hundredths {
    Hundredths(end - start).clamp(MIN_SIZE, MAX_SIZE)
}
