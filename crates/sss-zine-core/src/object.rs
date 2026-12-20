use crate::{
    BlendMode, DrawingObject, ImageObject, ObjectId, Opacity, Rotation, TextObject, frame::Frame,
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

    /// Sets how the colors of the object are put together with the colors under it.
    pub fn set_blend(&mut self, blend: BlendMode) {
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

    /// Sets whether the object is drawn on the sheet and in the pictures of the sheet.
    pub fn set_visible(&mut self, visible: bool) {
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

    /// Sets the angle of the object.
    pub fn set_rotation(&mut self, rotation: Rotation) {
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

    /// Sets whether the picture of the object is mirrored from left to right in its frame.
    pub fn set_flipped_horizontally(&mut self, flipped: bool) {
        self.flip_mut().horizontal = flipped;
    }

    /// Sets whether the picture of the object is mirrored from top to bottom in its frame.
    pub fn set_flipped_vertically(&mut self, flipped: bool) {
        self.flip_mut().vertical = flipped;
    }

    fn flip_mut(&mut self) -> &mut Flip {
        match self {
            Self::Image(image) => &mut image.flip,
            Self::Text(text) => &mut text.flip,
            Self::Drawing(drawing) => &mut drawing.flip,
        }
    }

    /// Sets how much the object hides what is under it.
    pub fn set_opacity(&mut self, opacity: Opacity) {
        match self {
            Self::Image(image) => image.opacity = opacity,
            Self::Text(text) => text.opacity = opacity,
            Self::Drawing(drawing) => drawing.opacity = opacity,
        }
    }

    /// Returns the frame of the object.
    pub fn frame(&self) -> Frame {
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

    /// Sets the identity of the object.
    pub fn set_id(&mut self, id: ObjectId) {
        match self {
            Self::Image(image) => image.id = id,
            Self::Text(text) => text.id = id,
            Self::Drawing(drawing) => drawing.id = id,
        }
    }

    /// Sets the frame of the object.
    pub fn set_frame(&mut self, frame: Frame) {
        match self {
            Self::Image(image) => image.set_frame(frame),
            Self::Text(text) => text.set_frame(frame),
            Self::Drawing(drawing) => drawing.set_frame(frame),
        }
    }
}
