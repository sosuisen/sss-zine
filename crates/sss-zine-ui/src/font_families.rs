use std::rc::Rc;

/// The font families that the artist can choose for a text object.
///
/// The entry point hands the font families of the OS to [`root`](crate::root).
/// A test hands a fixed list.
#[derive(Clone, PartialEq)]
pub struct FontFamilies(Rc<[String]>);

impl FontFamilies {
    /// Makes the list from the names of the font families.
    pub fn new(names: impl IntoIterator<Item = String>) -> Self {
        Self(names.into_iter().collect())
    }
}
