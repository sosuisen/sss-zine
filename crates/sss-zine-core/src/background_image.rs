use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use crate::{SheetSize, image_object::DecodedImage};

/// How the background image is placed on the sheet.
///
/// The sheet places the image again in this way when its size changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundPlacement {
    /// The image keeps its pixel size, and its center comes to the center of the sheet.
    Actual,
    /// The image keeps its ratio, and the whole image fits inside the sheet.
    ///
    /// A small image is enlarged. Its center comes to the center of the sheet.
    Fit,
}

/// What the artist chooses for a background image that was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundImageChoice {
    /// Place the image at its pixel size, in the center of the sheet.
    Actual,
    /// Fit the image to the sheet.
    Fit,
    /// Make the sheet the pixel size of the image, and place the image at its pixel size.
    SheetToImage,
}

/// Where the background image is on the sheet, in pixels of the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackgroundFrame {
    /// The left edge. It can be negative.
    pub x: i32,
    /// The top edge. It can be negative.
    pub y: i32,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
}

/// The image behind the objects of the sheet, over the color of the sheet.
///
/// It is not an object. The artist cannot select, move or delete it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundImage {
    pub(crate) path: PathBuf,
    pub(crate) placement: BackgroundPlacement,
    pub(crate) pixel_width: u32,
    pub(crate) pixel_height: u32,
    pub(crate) pixels: Arc<Vec<u8>>,
}

impl BackgroundImage {
    pub(crate) fn new(path: PathBuf, image: DecodedImage) -> Self {
        Self {
            path,
            placement: BackgroundPlacement::Actual,
            pixel_width: image.width,
            pixel_height: image.height,
            pixels: image.pixels,
        }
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

    /// Returns how the image is placed.
    ///
    /// It is [`BackgroundPlacement::Actual`] until the artist chooses.
    pub fn placement(&self) -> BackgroundPlacement {
        self.placement
    }

    /// Returns the number of pixels in a row of the image.
    pub fn pixel_width(&self) -> u32 {
        self.pixel_width
    }

    /// Returns the number of rows of pixels of the image.
    pub fn pixel_height(&self) -> u32 {
        self.pixel_height
    }

    /// Returns the decoded pixels of the image.
    ///
    /// The pixels go row by row from the top left.
    /// Each pixel takes 4 bytes: red, green, blue and alpha.
    /// The colors are not multiplied by the alpha.
    pub fn pixels(&self) -> &Arc<Vec<u8>> {
        &self.pixels
    }

    /// Returns the sheet size that has the pixel size of the image.
    ///
    /// Returns [`None`] when a side of the image is larger than [`SheetSize::MAX_SIDE`].
    pub fn sheet_size(&self) -> Option<SheetSize> {
        SheetSize::new(self.pixel_width, self.pixel_height).ok()
    }

    /// Returns where the image is on a sheet of the given size.
    ///
    /// A position that is not a whole number is rounded down.
    pub fn frame(&self, sheet: SheetSize) -> BackgroundFrame {
        let (width, height) = match self.placement {
            BackgroundPlacement::Actual => (self.pixel_width, self.pixel_height),
            BackgroundPlacement::Fit => self.fitted(sheet),
        };
        BackgroundFrame {
            x: centered(sheet.width(), width),
            y: centered(sheet.height(), height),
            width,
            height,
        }
    }

    fn fitted(&self, sheet: SheetSize) -> (u32, u32) {
        let (width, height) = (u64::from(self.pixel_width), u64::from(self.pixel_height));
        let (sheet_width, sheet_height) = (u64::from(sheet.width()), u64::from(sheet.height()));
        let (fitted_width, fitted_height) = if width * sheet_height >= height * sheet_width {
            (sheet_width, divided(height * sheet_width, width))
        } else {
            (divided(width * sheet_height, height), sheet_height)
        };
        (fitted_width.max(1) as u32, fitted_height.max(1) as u32)
    }
}

fn divided(numerator: u64, denominator: u64) -> u64 {
    (numerator + denominator / 2) / denominator
}

fn centered(sheet: u32, image: u32) -> i32 {
    (i64::from(sheet) - i64::from(image)).div_euclid(2) as i32
}
