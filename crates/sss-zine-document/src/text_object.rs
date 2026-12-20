use std::num::NonZeroU32;

use crate::object::Flip;
use crate::{
    BlendMode, FontSize, LetterSpacing, LineHeight, ObjectId, Opacity, RgbColor, Rotation,
    TextAlign, WritingMode, frame::Frame, text_format::TextFormat, text_shadow::TextShadow,
};

/// A text on the sheet.
///
/// It is a frame with a width and a height. The characters wrap at the width of the frame,
/// and all of them are shown. The height of the frame does not change how they are shown.
/// The app makes it when the artist adds a horizontal text or a vertical text.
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
    /// Makes a text without characters, in the default font and in black.
    ///
    /// It has the default format and the default shadow. It covers what is under it fully,
    /// is not turned and is not mirrored. `font_size` is in pixels of the sheet.
    pub fn new(
        id: ObjectId,
        frame: Frame,
        font_size: NonZeroU32,
        writing_mode: WritingMode,
    ) -> Self {
        Self {
            id,
            text: String::new(),
            font_size: font_size.get(),
            font_family: None,
            color: RgbColor::BLACK,
            format: TextFormat::default(),
            shadow: TextShadow::default(),
            frame,
            opacity: Opacity::FULL,
            blend: BlendMode::Normal,
            rotation: Rotation::ZERO,
            visible: true,
            flip: Flip::default(),
            writing_mode,
        }
    }

    /// Returns the identity of the text.
    pub fn id(&self) -> ObjectId {
        self.id
    }

    /// Returns the characters of the text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Sets the characters of the text.
    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }

    /// Returns the size of the font in pixels of the sheet.
    pub fn font_size(&self) -> u32 {
        self.font_size
    }

    /// Sets the size of the font.
    pub fn set_font_size(&mut self, size: FontSize) {
        self.font_size = size.get();
    }

    /// Returns the name of the font family, or [`None`] for the default font.
    ///
    /// The font may be missing from the computer. The screen draws the default font then.
    pub fn font_family(&self) -> Option<&str> {
        self.font_family.as_deref()
    }

    /// Sets the name of the font family. [`None`] is the default font.
    pub fn set_font_family(&mut self, family: Option<String>) {
        self.font_family = family;
    }

    /// Returns the color of the characters.
    pub fn color(&self) -> RgbColor {
        self.color
    }

    /// Sets the color of the characters.
    pub fn set_color(&mut self, color: RgbColor) {
        self.color = color;
    }

    /// Returns the format of the characters.
    pub fn format(&self) -> TextFormat {
        self.format
    }

    /// Sets the format of the characters.
    pub fn set_format(&mut self, format: TextFormat) {
        self.format = format;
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

    /// Sets the shadow under the characters.
    pub fn set_shadow(&mut self, shadow: TextShadow) {
        self.shadow = shadow;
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

    /// Returns the angle of the text.
    pub fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Returns the frame of the text.
    pub fn frame(&self) -> Frame {
        self.frame
    }

    /// Sets the frame of the text.
    pub fn set_frame(&mut self, frame: Frame) {
        self.frame = frame;
    }
}
