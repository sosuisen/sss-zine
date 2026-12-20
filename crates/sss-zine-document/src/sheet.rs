use crate::{BackgroundImage, Object, RgbColor, SheetSize};

/// A base sheet.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    pub(crate) size: SheetSize,
    pub(crate) objects: Vec<Object>,
    pub(crate) background: RgbColor,
    pub(crate) background_image: Option<BackgroundImage>,
}

impl Sheet {
    /// Makes a sheet. The objects go from the bottom to the top.
    pub fn new(
        size: SheetSize,
        objects: Vec<Object>,
        background: RgbColor,
        background_image: Option<BackgroundImage>,
    ) -> Self {
        Self {
            size,
            objects,
            background,
            background_image,
        }
    }

    /// Returns the color of the sheet behind the objects.
    pub fn background(&self) -> RgbColor {
        self.background
    }

    /// Returns the image over the color of the sheet and behind the objects, if there is one.
    pub fn background_image(&self) -> Option<&BackgroundImage> {
        self.background_image.as_ref()
    }

    /// Returns the size of the sheet.
    pub fn size(&self) -> SheetSize {
        self.size
    }

    /// Returns the objects on the sheet, from the bottom to the top.
    pub fn objects(&self) -> &[Object] {
        &self.objects
    }

    /// Returns the objects on the sheet, from the bottom to the top, to change them.
    pub fn objects_mut(&mut self) -> &mut Vec<Object> {
        &mut self.objects
    }

    /// Sets the size of the sheet.
    pub fn set_size(&mut self, size: SheetSize) {
        self.size = size;
    }

    /// Sets the color of the sheet behind the objects.
    pub fn set_background(&mut self, background: RgbColor) {
        self.background = background;
    }

    /// Sets the image over the color of the sheet. [`None`] takes the image away.
    pub fn set_background_image(&mut self, image: Option<BackgroundImage>) {
        self.background_image = image;
    }
}
