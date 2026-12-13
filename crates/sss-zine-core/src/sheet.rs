use std::cmp::Ordering;

use crate::{BackgroundColor, BackgroundImage, Object, ObjectId, SheetSize};

/// A base sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub(crate) size: SheetSize,
    pub(crate) objects: Vec<Object>,
    pub(crate) background: BackgroundColor,
    pub(crate) background_image: Option<BackgroundImage>,
}

impl Sheet {
    pub(crate) fn new(
        size: SheetSize,
        objects: Vec<Object>,
        background: BackgroundColor,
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
    pub fn background(&self) -> BackgroundColor {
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

    /// Returns the side of `to` where `id` lands when it takes the place of `to`.
    ///
    /// [`Event::ObjectReordered`](crate::Event::ObjectReordered) moves the object in this way.
    /// It is [`None`] when the two objects are the same, and when one of them is not on
    /// the sheet.
    pub fn drop_side(&self, id: ObjectId, to: ObjectId) -> Option<DropSide> {
        match self.index_of(to)?.cmp(&self.index_of(id)?) {
            Ordering::Greater => Some(DropSide::Above),
            Ordering::Less => Some(DropSide::Below),
            Ordering::Equal => None,
        }
    }

    pub(crate) fn contains(&self, point: (f32, f32)) -> bool {
        let x_range = 0. ..=self.size.width() as f32;
        let y_range = 0. ..=self.size.height() as f32;
        x_range.contains(&point.0) && y_range.contains(&point.1)
    }

    pub(crate) fn index_of(&self, id: ObjectId) -> Option<usize> {
        self.objects.iter().position(|object| object.id() == id)
    }

    pub(crate) fn center(&self) -> (f32, f32) {
        (
            self.size.width() as f32 / 2.,
            self.size.height() as f32 / 2.,
        )
    }
}

/// The side of an object in the stacking order where a moved object lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropSide {
    /// The moved object lands right above the object.
    Above,
    /// The moved object lands right below the object.
    Below,
}
