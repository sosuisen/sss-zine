use sss_zine_document::Sheet;
use sss_zine_render::{Rendered, render_sheet_pdf, render_sheet_png};

const PNG_SCALE: f32 = 1.;
const THUMBNAIL_SIDE: f32 = 256.;

pub(crate) fn draw_sheet_png(sheet: &Sheet) -> Option<Vec<u8>> {
    draw_scaled(sheet, PNG_SCALE)
}

pub(crate) fn draw_sheet_pdf(sheet: &Sheet) -> Vec<u8> {
    render_sheet_pdf(sheet).into_pdf()
}

pub(crate) fn draw_thumbnail(sheet: &Sheet) -> Option<Vec<u8>> {
    let size = sheet.size();
    let scale = THUMBNAIL_SIDE / size.width().max(size.height()) as f32;
    draw_scaled(sheet, scale)
}

fn draw_scaled(sheet: &Sheet, scale: f32) -> Option<Vec<u8>> {
    render_sheet_png(sheet, scale).ok().map(Rendered::into_png)
}
