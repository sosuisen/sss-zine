use drawing_function_api::ValidationError;

/// One or more validation errors of a drawing function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(Vec<ValidationError>);

impl Invalid {
    /// Returns an error that belongs to the field with `name`.
    #[must_use]
    pub fn field(name: &str, message: &str) -> Self {
        Self(vec![ValidationError {
            name: name.to_string(),
            message: message.to_string(),
        }])
    }

    /// Returns an error that belongs to no field.
    #[must_use]
    pub fn general(message: &str) -> Self {
        Self::field("", message)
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
