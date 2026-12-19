use drawing_function_api::{Localized, ValidationError};

/// The name of a field of a drawing function.
///
/// `#[derive(Arguments)]` makes one for each field, in the constant `FIELD` of the type:
/// `Self::FIELD.points` names the field `points`.
///
/// Take care: take the name from `FIELD` of your own arguments struct. The name of a field of
/// another struct compiles too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldName(&'static str);

impl FieldName {
    #[doc(hidden)]
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }
}

/// The text of a validation error, in English and Japanese.
///
/// `Message::new().en("Too many.").ja("多すぎます。")` has both texts. A plain `&str` is
/// the English text. The host shows the text in the language of the person, else the English
/// text, else the first text. A message without a text shows nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Message(Vec<Localized>);

impl Message {
    /// Returns a message without a text.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns this message with the English text `text`. It replaces an English text that
    /// the message already has.
    #[must_use]
    pub fn en(self, text: &str) -> Self {
        self.with("en", text)
    }

    /// Returns this message with the Japanese text `text`. It replaces a Japanese text that
    /// the message already has.
    #[must_use]
    pub fn ja(self, text: &str) -> Self {
        self.with("ja", text)
    }

    fn with(mut self, language: &str, text: &str) -> Self {
        match self.0.iter_mut().find(|given| given.language == language) {
            Some(given) => given.text = text.to_string(),
            None => self.0.push(Localized::new(language, text)),
        }
        self
    }
}

impl From<&str> for Message {
    fn from(text: &str) -> Self {
        Self::new().en(text)
    }
}

impl From<String> for Message {
    fn from(text: String) -> Self {
        Self::new().en(&text)
    }
}

impl From<&String> for Message {
    fn from(text: &String) -> Self {
        Self::new().en(text)
    }
}

/// One or more validation errors of a drawing function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(Vec<ValidationError>);

impl Invalid {
    fn of(name: &str, message: Message) -> Self {
        Self(vec![ValidationError {
            name: name.to_string(),
            message: message.0,
        }])
    }

    /// Returns an error that belongs to the field.
    ///
    /// Take care: give the name from `Self::FIELD` of your own arguments struct. The name of a
    /// field of another struct compiles too, and the error then belongs to that name.
    #[must_use]
    pub fn field(field: FieldName, message: impl Into<Message>) -> Self {
        Self::of(field.0, message.into())
    }

    /// Returns an error that belongs to no field.
    #[must_use]
    pub fn general(message: impl Into<Message>) -> Self {
        Self::of("", message.into())
    }

    /// Returns these errors, followed by the errors of `other`.
    #[must_use]
    pub fn and(mut self, other: Self) -> Self {
        self.0.extend(other.0);
        self
    }

    /// Returns the errors in the order of joining.
    #[must_use]
    pub fn errors(&self) -> &[ValidationError] {
        &self.0
    }
}
