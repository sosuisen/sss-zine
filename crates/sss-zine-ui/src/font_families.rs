use std::rc::Rc;

/// The font families that the artist can choose for a text object.
///
/// The entry point hands the font families of the OS to [`root`](crate::root).
/// A test hands a fixed list.
#[derive(Clone, PartialEq)]
pub struct FontFamilies(Rc<[String]>);

impl FontFamilies {
    /// Makes the list from the names of the font families.
    ///
    /// The menu shows the names in the order of the names. Upper case and lower case are
    /// the same in this order.
    pub fn new(names: impl IntoIterator<Item = String>) -> Self {
        let mut names: Vec<String> = names.into_iter().collect();
        names.sort_by_cached_key(|name| name.to_lowercase());
        Self(names.into())
    }

    pub(crate) fn names(&self) -> &[String] {
        &self.0
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.0.iter().any(|family| family.to_lowercase() == name)
    }
}
