use crate::object::Flip;
use crate::{
    BlendMode, LetterSpacing, LineHeight, ObjectId, Opacity, RgbColor, Rotation, TextAlign,
    WritingMode, resize::Frame, text_format::TextFormat, text_shadow::TextShadow,
};

/// A text on the sheet.
///
/// It is a frame with a width and a height. The characters wrap at the width of the frame,
/// and all of them are shown. The height of the frame does not change how they are shown.
/// It is made by [`Event::AddTextPressed`](crate::Event::AddTextPressed) and
/// [`Event::AddVerticalTextPressed`](crate::Event::AddVerticalTextPressed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextObject {
    pub(crate) id: ObjectId,
    pub(crate) text: String,
    pub(crate) font_size: u32,
    pub(crate) font_family: Option<String>,
    pub(crate) color: RgbColor,
    pub(crate) format: TextFormat,
    pub(crate) shadow: TextShadow,
    pub(crate) frame: Frame,
    pub(crate) opacity: Opacity,
    pub(crate) blend: BlendMode,
    pub(crate) rotation: Rotation,
    pub(crate) visible: bool,
    pub(crate) flip: Flip,
    pub(crate) writing_mode: WritingMode,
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

    /// Returns the color of the characters.
    pub fn color(&self) -> RgbColor {
        self.color
    }

    /// Returns whether the characters are bold.
    pub fn is_bold(&self) -> bool {
        self.format.bold
    }

    /// Returns whether the characters are italic.
    pub fn is_italic(&self) -> bool {
        self.format.italic
    }

    /// Returns how the lines sit between the left and the right sides of the frame.
    pub fn align(&self) -> TextAlign {
        self.format.align
    }

    /// Returns how the characters run.
    pub fn writing_mode(&self) -> WritingMode {
        self.writing_mode
    }

    /// Returns the shadow under the characters.
    pub fn shadow(&self) -> TextShadow {
        self.shadow
    }

    /// Returns the space between the characters.
    pub fn letter_spacing(&self) -> LetterSpacing {
        self.format.letter_spacing
    }

    /// Returns the height of the lines.
    pub fn line_height(&self) -> LineHeight {
        self.format.line_height
    }

    /// Returns the width of the frame in pixels of the sheet.
    pub fn width(&self) -> f64 {
        self.frame.width.pixels()
    }

    /// Returns the height of the frame in pixels of the sheet.
    pub fn height(&self) -> f64 {
        self.frame.height.pixels()
    }

    /// Returns the left edge in pixels from the left edge of the sheet.
    ///
    /// It can be negative.
    pub fn x(&self) -> f64 {
        self.frame.x.pixels()
    }

    /// Returns the top edge in pixels from the top edge of the sheet.
    ///
    /// It can be negative.
    pub fn y(&self) -> f64 {
        self.frame.y.pixels()
    }

    pub(crate) fn frame(&self) -> Frame {
        self.frame
    }

    pub(crate) fn set_frame(&mut self, frame: Frame) {
        self.frame = frame;
    }
}
