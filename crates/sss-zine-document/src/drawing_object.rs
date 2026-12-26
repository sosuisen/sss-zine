use std::sync::Arc;

use crate::object::Flip;
use drawing_function_api::{Argument, check_svg_limits};

use crate::{BlendMode, ObjectId, Opacity, Rotation, frame::Frame};

/// A drawing on the sheet: the SVG that a drawing function returned (ADR 012).
///
/// The app makes it when the artist chooses a drawing function.
/// The plugin version never changes. The plugin changes only through
/// [`set_plugin`](Self::set_plugin). The arguments and the SVG change together, each time
/// that `draw` succeeds.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingObject {
    pub(crate) id: ObjectId,
    pub(crate) plugin: String,
    pub(crate) plugin_version: u32,
    pub(crate) arguments: Vec<Argument>,
    pub(crate) svg: Arc<str>,
    pub(crate) is_svg_over_limit: bool,
    pub(crate) frame: Frame,
    pub(crate) opacity: Opacity,
    pub(crate) blend: BlendMode,
    pub(crate) rotation: Rotation,
    pub(crate) visible: bool,
    pub(crate) flip: Flip,
}

impl DrawingObject {
    /// Makes a drawing from what a `draw` that succeeded returned.
    ///
    /// It covers what is under it fully, is not turned and is not mirrored.
    /// `plugin` is the file name of the plugin. It can also be the place of the plugin,
    /// relative to the folder of the drawing functions, with `/`. The drawing keeps only the
    /// file name.
    pub fn new(
        id: ObjectId,
        plugin: String,
        plugin_version: u32,
        arguments: Vec<Argument>,
        svg: String,
        frame: Frame,
    ) -> Self {
        Self {
            id,
            plugin: plugin_file_name(&plugin).to_owned(),
            plugin_version,
            arguments,
            is_svg_over_limit: check_svg_limits(&svg).is_err(),
            svg: svg.into(),
            frame,
            opacity: Opacity::FULL,
            blend: BlendMode::Normal,
            rotation: Rotation::ZERO,
            visible: true,
            flip: Flip::default(),
        }
    }

    /// Returns the identity of the drawing.
    pub fn id(&self) -> ObjectId {
        self.id
    }

    /// Returns the file name of the plugin, without its folders.
    pub fn plugin(&self) -> &str {
        &self.plugin
    }

    /// Sets the file name of the plugin. The folders of `plugin` are left out.
    pub fn set_plugin(&mut self, plugin: &str) {
        plugin_file_name(plugin).clone_into(&mut self.plugin);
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
    /// Returns `None` when the SVG is over the limits of its length, of the depth of its elements
    /// or of the amount to draw. Then only the frame of the drawing is shown.
    pub fn svg(&self) -> Option<&str> {
        (!self.is_svg_over_limit).then_some(&*self.svg)
    }

    /// Returns the SVG as [`svg`](Self::svg) does, shared with the copies of this drawing.
    ///
    /// Two copies of a drawing whose SVG has not changed since one was copied from the other
    /// return the same [`Arc`], so [`Arc::ptr_eq`] tells that the SVGs are the same without
    /// reading them.
    pub fn shared_svg(&self) -> Option<&Arc<str>> {
        (!self.is_svg_over_limit).then_some(&self.svg)
    }

    /// Returns the drawing amount of the SVG (ADR 014).
    ///
    /// Returns `None` when the SVG is over a limit.
    pub fn svg_amount(&self) -> Option<u32> {
        check_svg_limits(&self.svg).ok()
    }

    /// Sets the arguments and the SVG of a `draw` that succeeded.
    pub fn set_drawn(&mut self, arguments: Vec<Argument>, svg: String) {
        self.arguments = arguments;
        self.is_svg_over_limit = check_svg_limits(&svg).is_err();
        self.svg = svg.into();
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

    /// Returns the angle of the drawing.
    pub fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Returns the frame of the drawing.
    pub fn frame(&self) -> Frame {
        self.frame
    }

    /// Sets the frame of the drawing.
    pub fn set_frame(&mut self, frame: Frame) {
        self.frame = frame;
    }
}

pub(crate) fn plugin_file_name(plugin: &str) -> &str {
    plugin.rsplit('/').next().unwrap_or(plugin)
}
