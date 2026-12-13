use crate::{ObjectId, ResizeHandle, resize::Frame};

/// A text on the sheet.
///
/// It is a frame with a width and a height. The characters wrap at the width of the frame,
/// and all of them are shown. The height of the frame does not change how they are shown.
/// It is made by [`Event::AddTextPressed`](crate::Event::AddTextPressed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextObject {
    pub(crate) id: ObjectId,
    pub(crate) text: String,
    pub(crate) font_size: u32,
    pub(crate) font_family: Option<String>,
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

    /// Returns the name of the font family, or [`None`] for the default font.
    ///
    /// The font may be missing from the computer. The screen draws the default font then.
    pub fn font_family(&self) -> Option<&str> {
        self.font_family.as_deref()
    }

    /// Returns the width of the frame in pixels of the sheet.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height of the frame in pixels of the sheet.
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

    /// Returns the point of a handle on the frame, in pixels of the sheet.
    ///
    /// The handles are on the four corners and on the middles of the four sides.
    pub fn handle_point(&self, handle: ResizeHandle) -> (f32, f32) {
        self.frame().handle_point(handle)
    }

    pub(crate) fn frame(&self) -> Frame {
        Frame {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }

    pub(crate) fn set_frame(&mut self, frame: Frame) {
        self.x = frame.x;
        self.y = frame.y;
        self.width = frame.width;
        self.height = frame.height;
    }
}
