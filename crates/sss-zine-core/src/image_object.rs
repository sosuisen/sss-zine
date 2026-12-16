use image::RgbaImage;

use crate::{BlendMode, Opacity, resize::Frame};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// The identity of an object on the sheet. It does not change while the app runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId(pub(crate) u64);

/// An image on the sheet.
///
/// It is made by [`Event::FilesDropped`](crate::Event::FilesDropped).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageObject {
    pub(crate) id: ObjectId,
    pub(crate) path: PathBuf,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) pixel_width: u32,
    pub(crate) pixel_height: u32,
    pub(crate) pixels: Arc<Vec<u8>>,
    pub(crate) opacity: Opacity,
    pub(crate) blend: BlendMode,
}

impl ImageObject {
    /// Returns the identity of the image.
    pub fn id(&self) -> ObjectId {
        self.id
    }

    /// Returns the file of the image.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the file name of the image, without the folder.
    pub fn file_name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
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

    /// Returns the number of pixels in a row of the image.
    ///
    /// It does not change when the image is resized on the sheet.
    pub fn pixel_width(&self) -> u32 {
        self.pixel_width
    }

    /// Returns the number of rows of pixels of the image.
    ///
    /// It does not change when the image is resized on the sheet.
    pub fn pixel_height(&self) -> u32 {
        self.pixel_height
    }

    /// Returns the decoded pixels of the image.
    ///
    /// The pixels fill [`ImageObject::pixel_width`] and [`ImageObject::pixel_height`].
    /// The pixels go row by row from the top left.
    /// Each pixel takes 4 bytes: red, green, blue and alpha.
    /// The colors are not multiplied by the alpha.
    pub fn pixels(&self) -> &Arc<Vec<u8>> {
        &self.pixels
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

pub(crate) struct DecodedImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Arc<Vec<u8>>,
}

pub(crate) fn decode(bytes: &[u8]) -> Option<DecodedImage> {
    let image = image::load_from_memory(bytes).ok()?.into_rgba8();
    Some(DecodedImage::from(image))
}

impl From<RgbaImage> for DecodedImage {
    fn from(image: RgbaImage) -> Self {
        Self {
            width: image.width(),
            height: image.height(),
            pixels: Arc::new(image.into_raw()),
        }
    }
}
