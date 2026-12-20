use crate::{ResizeHandle, resize::ResizeFrame};
use sss_zine_document::{Frame, Hundredths, Object, Rotation};

/// What the screen asks about the place of an object while the artist works on it.
pub trait ObjectGeometry {
    /// Returns whether the object contains the point, in pixels of the sheet.
    ///
    /// The left and top edges are inside. The right and bottom edges are outside.
    fn contains(&self, point: (f32, f32)) -> bool;

    /// Returns where a point of the frame comes on the sheet when the object turns by its
    /// angle around the center of the frame, in pixels of the sheet.
    fn turned(&self, point: (f32, f32)) -> (f32, f32);

    /// Returns the point of the frame that comes to `point` on the sheet when the object turns
    /// by its angle, in pixels of the sheet.
    ///
    /// It turns `point` back around the center of the frame.
    fn unturned(&self, point: (f32, f32)) -> (f32, f32);

    /// Returns the point of the frame that is drawn at `point` on the sheet, in pixels of the
    /// sheet.
    ///
    /// It turns `point` back around the center of the frame, and then mirrors it across the
    /// center for each flip of the object.
    fn frame_point_at(&self, point: (f32, f32)) -> (f32, f32);

    /// Returns the direction from the center of the frame to `point`, in degrees, or `None`
    /// when `point` is just on the center.
    ///
    /// Straight up is 0, and clockwise is positive. It is larger than -180 and up to 180.
    fn direction_of(&self, point: (f32, f32)) -> Option<f64>;

    /// Returns the point that stays where it is on the sheet while `handle` is dragged, in
    /// pixels of the sheet, without rounding.
    ///
    /// It is the point of the frame opposite to the handle, turned by the angle of the object.
    fn fixed_point(&self, handle: ResizeHandle) -> (f64, f64);

    /// Returns the point of a handle on the frame, in pixels of the sheet.
    ///
    /// The handles are on the four corners and on the middles of the four sides.
    fn handle_point(&self, handle: ResizeHandle) -> (f32, f32);
}

impl ObjectGeometry for Object {
    fn contains(&self, point: (f32, f32)) -> bool {
        let point = self.unturned(point);
        let left = self.x() as f32;
        let top = self.y() as f32;
        (left..left + self.width() as f32).contains(&point.0)
            && (top..top + self.height() as f32).contains(&point.1)
    }

    fn turned(&self, point: (f32, f32)) -> (f32, f32) {
        turned_by(self, point, self.rotation().degrees())
    }

    fn unturned(&self, point: (f32, f32)) -> (f32, f32) {
        turned_by(self, point, -self.rotation().degrees())
    }

    fn frame_point_at(&self, point: (f32, f32)) -> (f32, f32) {
        let (x, y) = self.unturned(point);
        let center = (
            (self.x() + self.width() / 2.) as f32,
            (self.y() + self.height() / 2.) as f32,
        );
        let mirrored = |value: f32, middle: f32, is_flipped: bool| {
            if is_flipped {
                2. * middle - value
            } else {
                value
            }
        };
        (
            mirrored(x, center.0, self.is_flipped_horizontally()),
            mirrored(y, center.1, self.is_flipped_vertically()),
        )
    }

    fn direction_of(&self, point: (f32, f32)) -> Option<f64> {
        let center = (self.x() + self.width() / 2., self.y() + self.height() / 2.);
        let (dx, dy) = (f64::from(point.0) - center.0, f64::from(point.1) - center.1);
        if dx == 0. && dy == 0. {
            return None;
        }
        Some(dx.atan2(-dy).to_degrees())
    }

    fn fixed_point(&self, handle: ResizeHandle) -> (f64, f64) {
        let point = self.frame().point_of(handle.opposite());
        turned_exactly(self, point, self.rotation().degrees())
    }

    fn handle_point(&self, handle: ResizeHandle) -> (f32, f32) {
        self.frame().handle_point(handle)
    }
}

fn turned_by(object: &Object, point: (f32, f32), degrees: f64) -> (f32, f32) {
    let (x, y) = turned_exactly(object, (f64::from(point.0), f64::from(point.1)), degrees);
    (x as f32, y as f32)
}

fn turned_exactly(object: &Object, point: (f64, f64), degrees: f64) -> (f64, f64) {
    let center = (
        object.x() + object.width() / 2.,
        object.y() + object.height() / 2.,
    );
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (dx, dy) = (point.0 - center.0, point.1 - center.1);
    (
        center.0 + dx * cos - dy * sin,
        center.1 + dx * sin + dy * cos,
    )
}

pub(crate) trait ObjectActions {
    fn move_to(&mut self, x: Hundredths, y: Hundredths);

    fn drag_to(&mut self, x: f32, y: f32);

    fn resize_to(&mut self, width: f64, height: f64) -> bool;
}

impl ObjectActions for Object {
    fn move_to(&mut self, x: Hundredths, y: Hundredths) {
        self.set_frame(self.frame().moved_to(x, y));
    }

    fn drag_to(&mut self, x: f32, y: f32) {
        self.set_frame(self.frame().dragged_to(x, y));
    }

    fn resize_to(&mut self, width: f64, height: f64) -> bool {
        let fixed = self.fixed_point(ResizeHandle::BottomRight);
        let degrees = self.rotation().degrees();
        let frame = Frame::sized(width, height, fixed, degrees);
        let current = self.frame();
        if (frame.width, frame.height) == (current.width, current.height) {
            return false;
        }
        self.set_frame(frame);
        true
    }
}

pub(crate) fn nearest_rotation(degrees: f64, step: i32) -> Rotation {
    let steps = (degrees.rem_euclid(360.) * 10. / f64::from(step)).round() as i32;
    let turn = 3600;
    Rotation::new((steps * step - Rotation::MIN).rem_euclid(turn) + Rotation::MIN)
        .expect("contract: a wrapped angle is in its range")
}
