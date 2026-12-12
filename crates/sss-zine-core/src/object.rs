use crate::{ImageObject, ObjectId, TextObject};

/// An object on the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Object {
    /// An image.
    Image(ImageObject),
    /// A text.
    Text(TextObject),
}

impl Object {
    /// Returns the identity of the object.
    pub fn id(&self) -> ObjectId {
        match self {
            Self::Image(image) => image.id,
            Self::Text(text) => text.id,
        }
    }

    /// Returns the width in pixels of the sheet.
    pub fn width(&self) -> u32 {
        match self {
            Self::Image(image) => image.width,
            Self::Text(text) => text.width,
        }
    }

    /// Returns the height in pixels of the sheet.
    pub fn height(&self) -> u32 {
        match self {
            Self::Image(image) => image.height,
            Self::Text(text) => text.height,
        }
    }

    /// Returns the left edge in pixels from the left edge of the sheet.
    ///
    /// It can be negative.
    pub fn x(&self) -> i32 {
        match self {
            Self::Image(image) => image.x,
            Self::Text(text) => text.x,
        }
    }

    /// Returns the top edge in pixels from the top edge of the sheet.
    ///
    /// It can be negative.
    pub fn y(&self) -> i32 {
        match self {
            Self::Image(image) => image.y,
            Self::Text(text) => text.y,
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

    /// Returns the image, or [`None`] when the object is not an image.
    pub fn as_image(&self) -> Option<&ImageObject> {
        match self {
            Self::Image(image) => Some(image),
            Self::Text(_) => None,
        }
    }

    /// Returns the text, or [`None`] when the object is not a text.
    pub fn as_text(&self) -> Option<&TextObject> {
        match self {
            Self::Image(_) => None,
            Self::Text(text) => Some(text),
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
        }
    }
}
