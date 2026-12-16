use drawing_function_api::Argument;

use crate::{BlendMode, ObjectId, Opacity, resize::Frame};

/// A drawing on the sheet: the SVG that a drawing function returned (ADR 012).
///
/// It is made by [`Event::DrawingFunctionChosen`](crate::Event::DrawingFunctionChosen).
/// The plugin and the plugin version never change. The arguments and the SVG change together,
/// each time that `draw` succeeds.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingObject {
    pub(crate) id: ObjectId,
    pub(crate) plugin: String,
    pub(crate) plugin_version: u32,
    pub(crate) arguments: Vec<Argument>,
    pub(crate) svg: String,
    pub(crate) is_svg_over_limit: bool,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) opacity: Opacity,
    pub(crate) blend: BlendMode,
}

impl DrawingObject {
    /// Returns the identity of the drawing.
    pub fn id(&self) -> ObjectId {
        self.id
    }

    /// Returns the place of the plugin, relative to the folder of the drawing functions.
    ///
    /// The folders are separated by `/` on every OS.
    pub fn plugin(&self) -> &str {
        &self.plugin
    }

    /// Returns the plugin version that draws the drawing.
    pub fn plugin_version(&self) -> u32 {
        self.plugin_version
    }

    /// Returns the arguments of the last `draw` that succeeded.
    pub fn arguments(&self) -> &[Argument] {
        &self.arguments
    }

    /// Returns the SVG that the last `draw` that succeeded returned.
    ///
    /// Returns `None` when the SVG came from a save file and is over the limits of its length or
    /// of the depth of its elements. Then only the frame of the drawing is shown.
    pub fn svg(&self) -> Option<&str> {
        (!self.is_svg_over_limit).then_some(self.svg.as_str())
    }

    /// Returns the width in pixels of the sheet.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height in pixels of the sheet.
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
