use std::{
    fmt,
    path::Path,
    sync::{Mutex, PoisonError},
};

use skia_safe::pdf;
use sss_zine_document::Sheet;

use crate::{
    RenderError, drawings::BitmapLimit, object::draw_sheet_limited, png::read_sheet,
    resources::Resources,
};

const POINTS_PER_INCH: f32 = 72.;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// A sheet drawn as a PDF of one page.
///
/// Its [`Debug`](fmt::Debug) text shows the number of bytes of the PDF, not the bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct RenderedPdf {
    pdf: Vec<u8>,
    missing_fonts: Vec<String>,
}

impl RenderedPdf {
    /// Returns the bytes of the PDF.
    pub fn pdf(&self) -> &[u8] {
        &self.pdf
    }

    /// Returns the bytes of the PDF, without copying them.
    pub fn into_pdf(self) -> Vec<u8> {
        self.pdf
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

impl fmt::Debug for RenderedPdf {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RenderedPdf")
            .field("pdf_bytes", &self.pdf.len())
            .field("missing_fonts", &self.missing_fonts)
            .finish()
    }
}

/// Returns the PDF of the sheet that the save file at `zine` holds.
///
/// The PDF is the one that [`render_sheet_pdf`] makes from the sheet. The file is read as
/// [`render_png`](crate::render_png) reads it.
///
/// # Errors
///
/// Returns [`RenderError::Read`] when the file cannot be read.
/// Returns [`RenderError::InvalidZine`] when the file is not a save file that
/// [`read_zine`](sss_zine_document::read_zine) can read. A file of more than
/// [`MAX_SAVE_FILE_SIZE`](sss_zine_document::MAX_SAVE_FILE_SIZE) bytes is not read to its end,
/// and is [`ReadZineError::TooLarge`](sss_zine_document::ReadZineError::TooLarge).
pub fn render_pdf(zine: &Path) -> Result<RenderedPdf, RenderError> {
    Ok(render_sheet_pdf(&read_sheet(zine)?))
}

/// Returns the PDF of a sheet. The PDF has one page (ADR 025).
///
/// The page has the size of the sheet on paper: the pixels of the sheet at the dots per inch
/// that [`SheetSize::dpi`](sss_zine_document::SheetSize::dpi) returns. The blur of a text
/// shadow is a picture with one pixel for each pixel of the sheet.
///
/// The sheet is drawn as [`draw_sheet`](crate::draw_sheet) draws it, with one difference: a
/// heavy drawing object is drawn without a bitmap, so it is made of vectors like a light one.
/// A text is in the PDF as text, with the characters of its font that it uses. An image has
/// the pixels of its file. A text in a font that this machine does not have is drawn with the
/// default font, and [`RenderedPdf::missing_fonts`] names the font.
///
/// A part of a text that starts with `http://` or `https://` is a link to that URL. The URL
/// ends before a blank, before a control character, before a character that is not ASCII, and
/// before `)`, `]`, `}`, `>`, `"` or `'`. The characters `.`, `,`, `;`, `:`, `!` and `?` at its end are
/// not in the URL. The link has one upright area for each line that the URL is in, and the
/// look of the text does not change.
///
/// The PDF holds no date and no title. The same sheet gives the same bytes when nothing else
/// draws a text with the same font at that moment.
///
/// It can be called on any thread. Calls at the same time make their PDFs one after another,
/// because Skia may write another Unicode value for a character when two PDFs with one font
/// are made together. It makes its own [`Resources`], and drops it after the drawing is
/// finished.
#[must_use]
pub fn render_sheet_pdf(sheet: &Sheet) -> RenderedPdf {
    let _one_at_a_time = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let size = sheet.size();
    let dpi = size.dpi() as f32;
    let scale = POINTS_PER_INCH / dpi;
    let page_size = (size.width() as f32 * scale, size.height() as f32 * scale);
    let resources = Resources::with_system_fonts();
    let mut bytes = Vec::new();
    let metadata = pdf::Metadata {
        raster_dpi: Some(dpi),
        ..pdf::Metadata::default()
    };
    let mut page = pdf::new_document(&mut bytes, Some(&metadata)).begin_page(page_size, None);
    let canvas = page.canvas();
    canvas.scale((scale, scale));
    draw_sheet_limited(canvas, sheet, 1., &resources, BitmapLimit::no_bitmap());
    page.end_page().close();
    let missing_fonts = resources.missing_fonts();
    drop(resources);
    RenderedPdf {
        pdf: bytes,
        missing_fonts,
    }
}
