use std::cmp::Ordering;

use sss_zine_document::{ObjectId, Sheet};

/// What the screen asks about the stacking order of a sheet while the artist changes it.
pub trait SheetOrder {
    /// Returns the side of `to` where `id` lands when it takes the place of `to`.
    ///
    /// [`Event::ObjectReordered`](crate::Event::ObjectReordered) moves the object in this way.
    /// It is [`None`] when the two objects are the same, and when one of them is not on
    /// the sheet.
    fn drop_side(&self, id: ObjectId, to: ObjectId) -> Option<DropSide>;
}

impl SheetOrder for Sheet {
    fn drop_side(&self, id: ObjectId, to: ObjectId) -> Option<DropSide> {
        match self.index_of(to)?.cmp(&self.index_of(id)?) {
            Ordering::Greater => Some(DropSide::Above),
            Ordering::Less => Some(DropSide::Below),
            Ordering::Equal => None,
        }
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

pub(crate) trait SheetPlaces {
    fn contains(&self, point: (f32, f32)) -> bool;

    fn index_of(&self, id: ObjectId) -> Option<usize>;

    fn center(&self) -> (f32, f32);
}

impl SheetPlaces for Sheet {
    fn contains(&self, point: (f32, f32)) -> bool {
        let x_range = 0. ..=self.size().width() as f32;
        let y_range = 0. ..=self.size().height() as f32;
        x_range.contains(&point.0) && y_range.contains(&point.1)
    }

    fn index_of(&self, id: ObjectId) -> Option<usize> {
        self.objects().iter().position(|object| object.id() == id)
    }

    fn center(&self) -> (f32, f32) {
        (
            self.size().width() as f32 / 2.,
            self.size().height() as f32 / 2.,
        )
    }
}
