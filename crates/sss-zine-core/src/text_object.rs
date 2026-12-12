use crate::ObjectId;

/// A text on the sheet.
///
/// It has a width. The characters wrap at the width, and all of them are shown.
/// The height follows the characters: the screen lays them out and tells the height
/// with [`Event::TextMeasured`](crate::Event::TextMeasured).
/// It is made by [`Event::AddTextPressed`](crate::Event::AddTextPressed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextObject {
    pub(crate) id: ObjectId,
    pub(crate) text: String,
    pub(crate) font_size: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) x: i32,
    pub(crate) y: i32,
}

impl TextObject {
    /// Returns the identity of the text.
    pub fn id(&self) -> ObjectId {
        self.id
    }

    /// Returns the characters of the text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the size of the font in pixels of the sheet.
    pub fn font_size(&self) -> u32 {
        self.font_size
    }

    /// Returns the width in pixels of the sheet.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height in pixels of the sheet.
    ///
    /// It is 0 until the screen tells the height of the characters.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Returns the left edge in pixels from the left edge of the sheet.
    ///
    /// It can be negative.
    pub fn x(&self) -> i32 {
        self.x
    }

    /// Returns the top edge in pixels from the top edge of the sheet.
    ///
    /// It can be negative.
    pub fn y(&self) -> i32 {
        self.y
    }
}
