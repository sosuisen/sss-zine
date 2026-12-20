use crate::{
    BlendMode, DrawingObject, ImageObject, ObjectId, Opacity, ResizeHandle, Rotation, TextObject,
    hundredths::Hundredths, resize::Frame,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Flip {
    pub(crate) horizontal: bool,
    pub(crate) vertical: bool,
}

/// An object on the sheet.
#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    /// An image.
    Image(ImageObject),
    /// A text.
    Text(TextObject),
    /// A drawing of a drawing function.
    Drawing(DrawingObject),
}

impl Object {
    /// Returns the identity of the object.
    pub fn id(&self) -> ObjectId {
        match self {
            Self::Image(image) => image.id,
            Self::Text(text) => text.id,
            Self::Drawing(drawing) => drawing.id,
        }
    }

    /// Returns the width in pixels of the sheet.
    pub fn width(&self) -> f64 {
        self.frame().width.pixels()
    }

    /// Returns the height in pixels of the sheet.
    pub fn height(&self) -> f64 {
        self.frame().height.pixels()
    }

    /// Returns the left edge in pixels from the left edge of the sheet.
    ///
    /// It can be negative.
    pub fn x(&self) -> f64 {
        self.frame().x.pixels()
    }

    /// Returns the top edge in pixels from the top edge of the sheet.
    ///
    /// It can be negative.
    pub fn y(&self) -> f64 {
        self.frame().y.pixels()
    }

    /// Returns how much the object hides what is under it.
    pub fn opacity(&self) -> Opacity {
        match self {
            Self::Image(image) => image.opacity,
            Self::Text(text) => text.opacity,
            Self::Drawing(drawing) => drawing.opacity,
        }
    }

    /// Returns how the colors of the object are put together with the colors under it.
    pub fn blend(&self) -> BlendMode {
        match self {
            Self::Image(image) => image.blend,
            Self::Text(text) => text.blend,
            Self::Drawing(drawing) => drawing.blend,
        }
    }

    pub(crate) fn set_blend(&mut self, blend: BlendMode) {
        match self {
            Self::Image(image) => image.blend = blend,
            Self::Text(text) => text.blend = blend,
            Self::Drawing(drawing) => drawing.blend = blend,
        }
    }

    /// Returns whether the object is drawn on the sheet and in the pictures of the sheet.
    pub fn is_visible(&self) -> bool {
        match self {
            Self::Image(image) => image.visible,
            Self::Text(text) => text.visible,
            Self::Drawing(drawing) => drawing.visible,
        }
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        match self {
            Self::Image(image) => image.visible = visible,
            Self::Text(text) => text.visible = visible,
            Self::Drawing(drawing) => drawing.visible = visible,
        }
    }

    /// Returns the angle of the object.
    pub fn rotation(&self) -> Rotation {
        match self {
            Self::Image(image) => image.rotation,
            Self::Text(text) => text.rotation,
            Self::Drawing(drawing) => drawing.rotation,
        }
    }

    pub(crate) fn set_rotation(&mut self, rotation: Rotation) {
        match self {
            Self::Image(image) => image.rotation = rotation,
            Self::Text(text) => text.rotation = rotation,
            Self::Drawing(drawing) => drawing.rotation = rotation,
        }
    }

    /// Returns whether the picture of the object is mirrored from left to right in its frame.
    pub fn is_flipped_horizontally(&self) -> bool {
        self.flip().horizontal
    }

    /// Returns whether the picture of the object is mirrored from top to bottom in its frame.
    pub fn is_flipped_vertically(&self) -> bool {
        self.flip().vertical
    }

    fn flip(&self) -> Flip {
        match self {
            Self::Image(image) => image.flip,
            Self::Text(text) => text.flip,
            Self::Drawing(drawing) => drawing.flip,
        }
    }

    pub(crate) fn flip_mut(&mut self) -> &mut Flip {
        match self {
            Self::Image(image) => &mut image.flip,
            Self::Text(text) => &mut text.flip,
            Self::Drawing(drawing) => &mut drawing.flip,
        }
    }

    pub(crate) fn set_opacity(&mut self, opacity: Opacity) {
        match self {
            Self::Image(image) => image.opacity = opacity,
            Self::Text(text) => text.opacity = opacity,
            Self::Drawing(drawing) => drawing.opacity = opacity,
        }
    }

    /// Returns whether the object contains the point, in pixels of the sheet.
    ///
    /// The left and top edges are inside. The right and bottom edges are outside.
    pub fn contains(&self, point: (f32, f32)) -> bool {
        let point = self.unturned(point);
        let left = self.x() as f32;
        let top = self.y() as f32;
        (left..left + self.width() as f32).contains(&point.0)
            && (top..top + self.height() as f32).contains(&point.1)
    }

    /// Returns where a point of the frame comes on the sheet when the object turns by its
    /// angle around the center of the frame, in pixels of the sheet.
    pub fn turned(&self, point: (f32, f32)) -> (f32, f32) {
        self.turned_by(point, self.rotation().degrees())
    }

    /// Returns the point of the frame that comes to `point` on the sheet when the object turns
    /// by its angle, in pixels of the sheet.
    ///
    /// It turns `point` back around the center of the frame.
    pub fn unturned(&self, point: (f32, f32)) -> (f32, f32) {
        self.turned_by(point, -self.rotation().degrees())
    }

    fn turned_by(&self, point: (f32, f32), degrees: f64) -> (f32, f32) {
        let (x, y) = self.turned_exactly((f64::from(point.0), f64::from(point.1)), degrees);
        (x as f32, y as f32)
    }

    fn turned_exactly(&self, point: (f64, f64), degrees: f64) -> (f64, f64) {
        let center = (self.x() + self.width() / 2., self.y() + self.height() / 2.);
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (dx, dy) = (point.0 - center.0, point.1 - center.1);
        (
            center.0 + dx * cos - dy * sin,
            center.1 + dx * sin + dy * cos,
        )
    }

    /// Returns the direction from the center of the frame to `point`, in degrees, or `None`
    /// when `point` is just on the center.
    ///
    /// Straight up is 0, and clockwise is positive. It is larger than -180 and up to 180.
    pub fn direction_of(&self, point: (f32, f32)) -> Option<f64> {
        let center = (self.x() + self.width() / 2., self.y() + self.height() / 2.);
        let (dx, dy) = (f64::from(point.0) - center.0, f64::from(point.1) - center.1);
        if dx == 0. && dy == 0. {
            return None;
        }
        Some(dx.atan2(-dy).to_degrees())
    }

    /// Returns the point that stays where it is on the sheet while `handle` is dragged, in
    /// pixels of the sheet, without rounding.
    ///
    /// It is the point of the frame opposite to the handle, turned by the angle of the object.
    pub fn fixed_point(&self, handle: ResizeHandle) -> (f64, f64) {
        let point = self.frame().point_of(handle.opposite());
        self.turned_exactly(point, self.rotation().degrees())
    }

    /// Returns the point of a handle on the frame, in pixels of the sheet.
    ///
    /// The handles are on the four corners and on the middles of the four sides.
    pub fn handle_point(&self, handle: ResizeHandle) -> (f32, f32) {
        self.frame().handle_point(handle)
    }

    pub(crate) fn frame(&self) -> Frame {
        match self {
            Self::Image(image) => image.frame(),
            Self::Text(text) => text.frame(),
            Self::Drawing(drawing) => drawing.frame(),
        }
    }

    /// Returns the image, or [`None`] when the object is not an image.
    pub fn as_image(&self) -> Option<&ImageObject> {
        match self {
            Self::Image(image) => Some(image),
            Self::Text(_) | Self::Drawing(_) => None,
        }
    }

    /// Returns the text, or [`None`] when the object is not a text.
    pub fn as_text(&self) -> Option<&TextObject> {
        match self {
            Self::Image(_) | Self::Drawing(_) => None,
            Self::Text(text) => Some(text),
        }
    }

    /// Returns the drawing, or [`None`] when the object is not a drawing.
    pub fn as_drawing(&self) -> Option<&DrawingObject> {
        match self {
            Self::Image(_) | Self::Text(_) => None,
            Self::Drawing(drawing) => Some(drawing),
        }
    }

    pub(crate) fn set_id(&mut self, id: ObjectId) {
        match self {
            Self::Image(image) => image.id = id,
            Self::Text(text) => text.id = id,
            Self::Drawing(drawing) => drawing.id = id,
        }
    }

    pub(crate) fn move_to(&mut self, x: Hundredths, y: Hundredths) {
        self.change_frame(self.frame().moved_to(x, y));
    }

    pub(crate) fn drag_to(&mut self, x: f32, y: f32) {
        self.change_frame(self.frame().dragged_to(x, y));
    }

    pub(crate) fn resize_to(&mut self, width: f64, height: f64) -> bool {
        let fixed = self.fixed_point(ResizeHandle::BottomRight);
        let degrees = self.rotation().degrees();
        let frame = Frame::sized(width, height, fixed, degrees);
        let current = self.frame();
        if (frame.width, frame.height) == (current.width, current.height) {
            return false;
        }
        self.change_frame(frame);
        true
    }

    fn change_frame(&mut self, frame: Frame) {
        match self {
            Self::Image(image) => image.set_frame(frame),
            Self::Text(text) => text.set_frame(frame),
            Self::Drawing(drawing) => drawing.set_frame(frame),
        }
    }
}
