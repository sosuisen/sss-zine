/// What the artist chooses for a background image that was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundImageChoice {
    /// Place the image at its pixel size, in the center of the sheet.
    Actual,
    /// Fit the image to the sheet.
    Fit,
    /// Make the sheet the pixel size of the image, and place the image at its pixel size.
    SheetToImage,
}
