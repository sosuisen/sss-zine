use crate::{
    BlendMode, DrawingObject, ImageObject, ObjectId, Opacity, ResizeHandle, TextObject,
    resize::Frame,
};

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
    pub fn width(&self) -> u32 {
        match self {
            Self::Image(image) => image.width,
            Self::Text(text) => text.width,
            Self::Drawing(drawing) => drawing.width,
        }
    }

    /// Returns the height in pixels of the sheet.
    pub fn height(&self) -> u32 {
        match self {
            Self::Image(image) => image.height,
            Self::Text(text) => text.height,
            Self::Drawing(drawing) => drawing.height,
        }
    }

    /// Returns the left edge in pixels from the left edge of the sheet.
    ///
    /// It can be negative.
    pub fn x(&self) -> i32 {
        match self {
            Self::Image(image) => image.x,
            Self::Text(text) => text.x,
            Self::Drawing(drawing) => drawing.x,
        }
    }

    /// Returns the top edge in pixels from the top edge of the sheet.
    ///
    /// It can be negative.
    pub fn y(&self) -> i32 {
        match self {
            Self::Image(image) => image.y,
            Self::Text(text) => text.y,
            Self::Drawing(drawing) => drawing.y,
        }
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
        let left = self.x() as f32;
        let top = self.y() as f32;
        (left..left + self.width() as f32).contains(&point.0)
            && (top..top + self.height() as f32).contains(&point.1)
    }

    /// Returns the point of a handle on the frame, in pixels of the sheet.
    ///
    /// The handles are on the four corners and on the middles of the four sides.
    pub fn handle_point(&self, handle: ResizeHandle) -> (f32, f32) {
        self.frame().handle_point(handle)
    }

    fn frame(&self) -> Frame {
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

    pub(crate) fn move_to(&mut self, x: i32, y: i32) {
        match self {
            Self::Image(image) => {
                image.x = x;
                image.y = y;
            }
            Self::Text(text) => {
                text.x = x;
                text.y = y;
            }
            Self::Drawing(drawing) => {
                drawing.x = x;
                drawing.y = y;
            }
        }
    }
}
