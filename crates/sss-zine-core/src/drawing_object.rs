use crate::object::Flip;
use drawing_function_api::Argument;

use crate::{BlendMode, ObjectId, Opacity, Rotation, resize::Frame};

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
    pub(crate) frame: Frame,
    pub(crate) opacity: Opacity,
    pub(crate) blend: BlendMode,
    pub(crate) rotation: Rotation,
    pub(crate) visible: bool,
    pub(crate) flip: Flip,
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
    pub fn width(&self) -> f64 {
        self.frame.width.pixels()
    }

    /// Returns the height in pixels of the sheet.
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
