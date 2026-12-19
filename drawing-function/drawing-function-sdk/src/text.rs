use drawing_function_api::Localized;

/// A text in one language, fixed when the plugin is compiled: a text of the name or the
/// description of a drawing function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text {
    /// The language tag, such as `en` or `ja`.
    pub language: &'static str,
    /// The text in that language.
    pub text: &'static str,
}

impl Text {
    /// Returns the text `text` in the language `language`.
    #[must_use]
    pub const fn new(language: &'static str, text: &'static str) -> Self {
        Self { language, text }
    }
}

impl From<Text> for Localized {
    fn from(text: Text) -> Self {
        Self::new(text.language, text.text)
    }
}
