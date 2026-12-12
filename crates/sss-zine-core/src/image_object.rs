use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use image::ImageReader;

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
    pub(crate) pixels: Arc<Vec<u8>>,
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

    /// Returns whether the image contains the point, in pixels of the sheet.
    ///
    /// The left and top edges are inside. The right and bottom edges are outside.
    pub fn contains(&self, point: (f32, f32)) -> bool {
        let left = self.x as f32;
        let top = self.y as f32;
        (left..left + self.width as f32).contains(&point.0)
            && (top..top + self.height as f32).contains(&point.1)
    }

    /// Returns the decoded pixels of the image.
    ///
    /// The pixels go row by row from the top left.
    /// Each pixel takes 4 bytes: red, green, blue and alpha.
    /// The colors are not multiplied by the alpha.
    pub fn pixels(&self) -> &Arc<Vec<u8>> {
        &self.pixels
    }
}

pub(crate) struct DecodedImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Arc<Vec<u8>>,
}

pub(crate) fn decode(path: &Path) -> Option<DecodedImage> {
    let image = ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .into_rgba8();
    Some(DecodedImage {
        width: image.width(),
        height: image.height(),
        pixels: Arc::new(image.into_raw()),
    })
}
