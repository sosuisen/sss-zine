/// A text in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Localized {
    /// The language tag, such as `en` or `ja-JP`.
    pub language: String,
    /// The text in that language.
    pub text: String,
}

impl Localized {
    /// Returns the text `text` in the language `language`.
    #[must_use]
    pub fn new(language: &str, text: &str) -> Self {
        Self {
            language: language.to_string(),
            text: text.to_string(),
        }
    }
}

/// Returns the text of `texts` to show in the language `language`.
///
/// It is the text in `language`, else the text in English, else the first text.
/// A tag is compared by its part before `-`, without case: `ja-JP` and `JA` are `ja`.
/// When a language has two or more texts, the earlier one is taken.
/// Returns `None` when `texts` is empty.
#[must_use]
pub fn localized_text<'a>(texts: &'a [Localized], language: &str) -> Option<&'a str> {
    let in_language = |wanted: &str| {
        texts
            .iter()
            .find(|text| primary(&text.language).eq_ignore_ascii_case(primary(wanted)))
    };
    in_language(language)
        .or_else(|| in_language("en"))
        .or_else(|| texts.first())
        .map(|text| text.text.as_str())
}

fn primary(tag: &str) -> &str {
    tag.split('-').next().unwrap_or(tag)
}
