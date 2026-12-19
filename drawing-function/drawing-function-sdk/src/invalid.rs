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

/// One or more validation errors of a drawing function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(Vec<ValidationError>);

impl Invalid {
    fn of(name: &str, message: &str) -> Self {
        Self(vec![ValidationError {
            name: name.to_string(),
            message: vec![Localized::new("en", message)],
        }])
    }

    /// Returns an error that belongs to the field.
    ///
    /// Take care: give the name from `Self::FIELD` of your own arguments struct. The name of a
    /// field of another struct compiles too, and the error then belongs to that name.
    #[must_use]
    pub fn field(field: FieldName, message: &str) -> Self {
        Self::of(field.0, message)
    }

    /// Returns an error that belongs to no field.
    #[must_use]
    pub fn general(message: &str) -> Self {
        Self::of("", message)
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
