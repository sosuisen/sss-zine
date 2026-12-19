/// The language of the text on the screen.
///
/// See [`Model::language`](crate::Model::language).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// English, with the tag `en`.
    #[default]
    English,
    /// Japanese, with the tag `ja`.
    Japanese,
}

impl Language {
    pub(crate) fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "en" => Some(Self::English),
            "ja" => Some(Self::Japanese),
            _ => None,
        }
    }
}
