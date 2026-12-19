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
    pub(crate) fn of_os(os_language: Option<&str>) -> Self {
        let primary = |tag: &str| tag.split(['-', '_']).next() == Some("ja");
        if os_language.is_some_and(primary) {
            Self::Japanese
        } else {
            Self::English
        }
    }

    /// Returns the language tag: `en` or `ja`.
    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Japanese => "ja",
        }
    }

    pub(crate) fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "en" => Some(Self::English),
            "ja" => Some(Self::Japanese),
            _ => None,
        }
    }
}
