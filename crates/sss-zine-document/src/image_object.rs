use crate::object::Flip;
use image::{ImageDecoder, ImageFormat, ImageReader, RgbaImage, metadata::Orientation};

use crate::{BlendMode, Opacity, Rotation, frame::Frame};
use std::{
    io::Cursor,
    path::{Path, PathBuf},
    sync::Arc,
};

const BMP_INFO_SIZES: [u16; 8] = [12, 16, 40, 52, 56, 64, 108, 124];

/// The identity of an object on the sheet. It does not change while the app runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId(pub(crate) u64);

impl ObjectId {
    /// Makes the identity of the given number.
    ///
    /// Two objects on a sheet must not have the same number.
    pub fn new(number: u64) -> Self {
        Self(number)
    }
}

/// An image on the sheet.
///
/// The app makes it when the artist adds an image file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageObject {
    pub(crate) id: ObjectId,
    pub(crate) path: PathBuf,
    pub(crate) frame: Frame,
    pub(crate) pixel_width: u32,
    pub(crate) pixel_height: u32,
    pub(crate) pixels: Arc<Vec<u8>>,
    pub(crate) opacity: Opacity,
    pub(crate) blend: BlendMode,
    pub(crate) rotation: Rotation,
    pub(crate) visible: bool,
    pub(crate) flip: Flip,
}

impl ImageObject {
    /// Makes an image that covers what is under it fully, is not turned and is not mirrored.
    ///
    /// `path` is the file that the image was read from.
    pub fn new(id: ObjectId, path: PathBuf, frame: Frame, image: DecodedImage) -> Self {
        Self {
            id,
            path,
            frame,
            pixel_width: image.width,
            pixel_height: image.height,
            pixels: image.pixels,
            opacity: Opacity::FULL,
            blend: BlendMode::Normal,
            rotation: Rotation::ZERO,
            visible: true,
            flip: Flip::default(),
        }
    }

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

    /// Returns the angle of the image.
    pub fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Returns the frame of the image.
    pub fn frame(&self) -> Frame {
        self.frame
    }

    /// Sets the frame of the image.
    pub fn set_frame(&mut self, frame: Frame) {
        self.frame = frame;
    }
}

/// The pixels of an image file.
///
/// The pixels go row by row from the top left.
/// Each pixel takes 4 bytes: red, green, blue and alpha.
/// The colors are not multiplied by the alpha.
pub struct DecodedImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Arc<Vec<u8>>,
}

impl DecodedImage {
    /// Returns the pixels that the bytes of a PNG, JPEG, BMP, GIF or WebP file hold.
    ///
    /// The pixels are turned and flipped by the EXIF orientation of the file, if it has one.
    /// The width and the height are those after the turn.
    ///
    /// Returns [`None`] when the bytes are not such a file, and when the image has no width or
    /// no height.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let format = placeable_format(bytes)?;
        let mut image = image::load_from_memory_with_format(bytes, format).ok()?;
        image.apply_orientation(orientation_of(bytes, format));
        let image = image.into_rgba8();
        (image.width() > 0 && image.height() > 0).then(|| Self::from_rgba(image))
    }

    /// Returns the width and the height that a PNG, JPEG, BMP, GIF or WebP file tells.
    ///
    /// The pixels are not decoded. The size is the one before the turn by the EXIF orientation.
    ///
    /// Returns [`None`] when the bytes are not such a file, and when the size cannot be read.
    pub fn stored_size(bytes: &[u8]) -> Option<(u32, u32)> {
        ImageReader::with_format(Cursor::new(bytes), placeable_format(bytes)?)
            .into_dimensions()
            .ok()
    }

    /// Returns whether the head of a file shows a PNG, JPEG, BMP, GIF or WebP file.
    pub fn is_head_of_image(head: &[u8]) -> bool {
        placeable_format(head).is_some()
    }

    /// Returns the number of pixels in a row.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the number of rows of pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    pub(crate) fn from_rgba(image: RgbaImage) -> Self {
        Self {
            width: image.width(),
            height: image.height(),
            pixels: Arc::new(image.into_raw()),
        }
    }
}

fn orientation_of(bytes: &[u8], format: ImageFormat) -> Orientation {
    ImageReader::with_format(Cursor::new(bytes), format)
        .into_decoder()
        .and_then(|mut decoder| decoder.orientation())
        .unwrap_or(Orientation::NoTransforms)
}

fn placeable_format(bytes: &[u8]) -> Option<ImageFormat> {
    image::guess_format(bytes)
        .ok()
        .filter(|format| match format {
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif | ImageFormat::WebP => true,
            ImageFormat::Bmp => has_bmp_info_size(bytes),
            _ => false,
        })
}

fn has_bmp_info_size(bytes: &[u8]) -> bool {
    bytes
        .get(14..16)
        .map(|size| u16::from_le_bytes([size[0], size[1]]))
        .is_some_and(|size| BMP_INFO_SIZES.contains(&size))
}
