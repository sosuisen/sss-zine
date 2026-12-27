use std::{
    error::Error,
    fmt,
    fs::File,
    io::{self, Read},
    path::Path,
};

use skia_safe::{Color, EncodedImageFormat, Image, surfaces};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, Sheet, SheetSize, read_zine};

use crate::{drawings::BitmapLimit, object::draw_sheet_limited, resources::Resources};

/// The largest width and the largest height of a PNG in pixels.
///
/// It is the largest side of a sheet, so every sheet can be drawn at a scale of 1.
pub const MAX_PNG_SIDE: u32 = SheetSize::MAX_SIDE;

/// A sheet drawn as a PNG.
///
/// Its [`Debug`](fmt::Debug) text shows the number of bytes of the PNG, not the bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct Rendered {
    png: Vec<u8>,
    width: u32,
    height: u32,
    missing_fonts: Vec<String>,
}

impl Rendered {
    /// Returns the bytes of the PNG.
    pub fn png(&self) -> &[u8] {
        &self.png
    }

    /// Returns the bytes of the PNG, without copying them.
    pub fn into_png(self) -> Vec<u8> {
        self.png
    }

    /// Returns the width of the PNG in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height of the PNG in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Returns the font families that this machine does not have, of the text objects that
    /// were drawn.
    ///
    /// Such a text is drawn with the default font. The font of a hidden text object is not
    /// in the list. Each name is there once, and the names are sorted.
    pub fn missing_fonts(&self) -> &[String] {
        &self.missing_fonts
    }
}

impl fmt::Debug for Rendered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Rendered")
            .field("png", &format_args!("{} bytes", self.png.len()))
            .field("width", &self.width)
            .field("height", &self.height)
            .field("missing_fonts", &self.missing_fonts)
            .finish()
    }
}

/// A sheet could not be drawn as a PNG, or its save file could not be read for a PNG or a PDF.
#[derive(Debug)]
#[non_exhaustive]
pub enum RenderError {
    /// The file could not be read.
    Read(io::Error),
    /// The file is not a save file that this crate can read.
    InvalidZine(ReadZineError),
    /// The scale is not a finite number above 0.
    InvalidScale,
    /// The width or the height of the PNG would be larger than [`MAX_PNG_SIDE`].
    PngTooLarge,
    /// Skia could not make the bitmap, or could not turn it into a PNG.
    DrawingFailed,
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => write!(formatter, "the file could not be read: {error}"),
            Self::InvalidZine(ReadZineError::Invalid) => {
                formatter.write_str("the file is not a zine file, or it is broken")
            }
            Self::InvalidZine(ReadZineError::NewerVersion) => {
                formatter.write_str("a newer version of the app made the zine file")
            }
            Self::InvalidZine(ReadZineError::TooLarge) => {
                formatter.write_str("the contents of the zine file are too large")
            }
            Self::InvalidScale => formatter.write_str("the scale is not a finite number above 0"),
            Self::PngTooLarge => write!(
                formatter,
                "a side of the PNG would be longer than {MAX_PNG_SIDE} pixels"
            ),
            Self::DrawingFailed => formatter.write_str("the PNG could not be made"),
        }
    }
}

impl Error for RenderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            _ => None,
        }
    }
}

/// Returns the PNG of the sheet that the save file at `zine` holds.
///
/// `scale` is the number of pixels of the PNG for one pixel of the sheet. The width and the
/// height of the PNG are those of the sheet times `scale`, rounded to the nearest pixel, and
/// at least 1 pixel.
///
/// The sheet is drawn as [`draw_sheet`](crate::draw_sheet) draws it, but the bitmap of a heavy
/// drawing object may have as many pixels as the PNG has, so it stays sharp above a scale
/// of 1. A drawing object is drawn from the SVG in the file, so no plugin is needed. A text in a font that this machine does not have is drawn
/// with the default font, and [`Rendered::missing_fonts`] names the font. This is not an error.
///
/// It can be called on any thread. It makes its own [`Resources`], and drops it after the
/// drawing is finished.
///
/// # Errors
///
/// Returns [`RenderError::Read`] when the file cannot be read.
/// Returns [`RenderError::InvalidZine`] when the file is not a save file that
/// [`read_zine`] can read. A file of more than [`MAX_SAVE_FILE_SIZE`] bytes is not read to
/// its end, and is [`ReadZineError::TooLarge`].
/// Returns the errors of [`render_sheet_png`].
pub fn render_png(zine: &Path, scale: f32) -> Result<Rendered, RenderError> {
    render_sheet_png(&read_sheet(zine)?, scale)
}

pub(crate) fn read_sheet(zine: &Path) -> Result<Sheet, RenderError> {
    let bytes = read_within(zine, MAX_SAVE_FILE_SIZE)?;
    read_zine(&bytes, MAX_SAVE_FILE_SIZE).map_err(RenderError::InvalidZine)
}

fn read_within(path: &Path, max_size: u64) -> Result<Vec<u8>, RenderError> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(RenderError::Read)?
        .take(max_size.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(RenderError::Read)?;
    if bytes.len() as u64 > max_size {
        return Err(RenderError::InvalidZine(ReadZineError::TooLarge));
    }
    Ok(bytes)
}

/// Returns the PNG of a sheet, as [`render_png`] makes it from a save file.
///
/// # Errors
///
/// Returns [`RenderError::InvalidScale`] when `scale` is not a finite number above 0.
/// Returns [`RenderError::PngTooLarge`] when the width or the height of the PNG would be larger
/// than [`MAX_PNG_SIDE`].
/// Returns [`RenderError::DrawingFailed`] when Skia cannot make the PNG.
pub fn render_sheet_png(sheet: &Sheet, scale: f32) -> Result<Rendered, RenderError> {
    if !(scale.is_finite() && scale > 0.) {
        return Err(RenderError::InvalidScale);
    }
    let size = sheet.size();
    let (width, height) = (side(size.width(), scale)?, side(size.height(), scale)?);
    let (image, missing_fonts) = draw(sheet, scale, (width, height))?;
    let png = image
        .encode(None, EncodedImageFormat::PNG, None)
        .ok_or(RenderError::DrawingFailed)?;
    Ok(Rendered {
        png: png.as_bytes().to_vec(),
        width,
        height,
        missing_fonts,
    })
}

fn draw(
    sheet: &Sheet,
    scale: f32,
    (width, height): (u32, u32),
) -> Result<(Image, Vec<String>), RenderError> {
    let mut surface = surfaces::raster_n32_premul((width as i32, height as i32))
        .ok_or(RenderError::DrawingFailed)?;
    let background = sheet.background();
    surface.canvas().clear(Color::from_rgb(
        background.red(),
        background.green(),
        background.blue(),
    ));
    let resources = Resources::with_system_fonts();
    draw_sheet_limited(
        surface.canvas(),
        sheet,
        scale,
        &resources,
        BitmapLimit::of_png(sheet, scale),
    );
    let image = surface.image_snapshot();
    drop(surface);
    let missing_fonts = resources.missing_fonts();
    drop(resources);
    Ok((image, missing_fonts))
}

fn side(length: u32, scale: f32) -> Result<u32, RenderError> {
    let side = (length as f32 * scale).round().max(1.);
    if side > MAX_PNG_SIDE as f32 {
        return Err(RenderError::PngTooLarge);
    }
    Ok(side as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 上限ちょうどの大きさのファイルは読まれる。上限を1バイトでも超えるファイルは、大きすぎるというエラーになる。
    #[test]
    fn file_is_read_up_to_the_limit_and_a_larger_file_is_too_large() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("sample.zine");
        std::fs::write(&file, b"sample").unwrap();

        let at_the_limit = read_within(&file, 6);
        let above_the_limit = read_within(&file, 5);

        assert_eq!(at_the_limit.unwrap(), b"sample");
        assert!(matches!(
            above_the_limit,
            Err(RenderError::InvalidZine(ReadZineError::TooLarge))
        ));
    }
}
