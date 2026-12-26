const PNG_EXTENSION: &str = "png";
const PDF_EXTENSION: &str = "pdf";

/// The kind of file that the sheet is exported to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    /// One PNG image of the size of the sheet in pixels.
    Png,
    /// A PDF of one page.
    Pdf,
}

impl ExportKind {
    /// Returns the extension of a file of this kind, in small letters and without the dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => PNG_EXTENSION,
            Self::Pdf => PDF_EXTENSION,
        }
    }
}
