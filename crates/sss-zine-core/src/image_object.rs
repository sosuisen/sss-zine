// Image objects on the sheet.

use std::path::{Path, PathBuf};

/// The identity of an object on the sheet. It does not change while the app runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId(pub(crate) u64);

/// An image on the sheet.
///
/// It is made by [`Event::DropFiles`](crate::Event::DropFiles).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageObject {
    pub(crate) id: ObjectId,
    pub(crate) path: PathBuf,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) x: i32,
    pub(crate) y: i32,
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
}

// The size in pixels of a PNG or JPEG file.
// `None` for any other file, and for a file that cannot be read.
// The format is decided by the content of the file, not by its name.
pub(crate) fn pixel_size(path: &Path) -> Option<(u32, u32)> {
    let size = imagesize::size(path).ok()?;
    Some((
        u32::try_from(size.width).ok()?,
        u32::try_from(size.height).ok()?,
    ))
}
