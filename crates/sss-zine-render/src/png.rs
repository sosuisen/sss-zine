use std::{fs, io, path::Path};

use skia_safe::{Color, EncodedImageFormat, surfaces};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, Sheet, read_zine};

use crate::{object::draw_sheet, resources::Resources};

/// A sheet drawn as a PNG.
#[derive(Debug, Clone, PartialEq, Eq)]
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

    /// Returns the font families of the text objects that this machine does not have.
    ///
    /// Such a text is drawn with the default font. Each name is there once, and the names
    /// are sorted.
    pub fn missing_fonts(&self) -> &[String] {
        &self.missing_fonts
    }
}

/// A sheet could not be drawn as a PNG.
#[derive(Debug)]
pub enum RenderError {
    /// The file could not be read.
    Read(io::Error),
    /// The file is not a save file that this crate can read.
    InvalidZine(ReadZineError),
    /// Skia could not make the bitmap, or could not turn it into a PNG.
    DrawingFailed,
}

/// Returns the PNG of the sheet that the save file at `zine` holds.
///
/// # Errors
///
/// Returns [`RenderError::Read`] when the file cannot be read.
/// Returns [`RenderError::InvalidZine`] when the file is not a save file.
/// Returns [`RenderError::DrawingFailed`] when Skia cannot make the PNG.
pub fn render_png(zine: &Path, scale: f32) -> Result<Rendered, RenderError> {
    let bytes = fs::read(zine).map_err(RenderError::Read)?;
    let sheet = read_zine(&bytes, MAX_SAVE_FILE_SIZE).map_err(RenderError::InvalidZine)?;
    render_sheet_png(&sheet, scale)
}

fn render_sheet_png(sheet: &Sheet, scale: f32) -> Result<Rendered, RenderError> {
    let size = sheet.size();
    let side = |length: u32| (length as f32 * scale).round().max(1.) as u32;
    let (width, height) = (side(size.width()), side(size.height()));
    let mut surface = surfaces::raster_n32_premul((width as i32, height as i32))
        .ok_or(RenderError::DrawingFailed)?;
    let background = sheet.background();
    surface.canvas().clear(Color::from_rgb(
        background.red(),
        background.green(),
        background.blue(),
    ));
    let resources = Resources::with_system_fonts();
    draw_sheet(surface.canvas(), sheet, scale, &resources);
    let png = surface
        .image_snapshot()
        .encode(None, EncodedImageFormat::PNG, None)
        .ok_or(RenderError::DrawingFailed)?;
    Ok(Rendered {
        png: png.as_bytes().to_vec(),
        width,
        height,
        missing_fonts: resources.missing_fonts(),
    })
}
