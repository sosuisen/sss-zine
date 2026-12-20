use std::thread;

use skia_safe::{Color, EncodedImageFormat, surfaces};
use sss_zine_document::Sheet;
use sss_zine_render::{Resources, draw_sheet};

const PNG_SCALE: f32 = 1.;
const THUMBNAIL_SIDE: f32 = 256.;

pub(crate) fn draw_sheet_png(sheet: Sheet) -> Option<Vec<u8>> {
    draw_scaled(sheet, PNG_SCALE)
}

pub(crate) fn draw_thumbnail(sheet: Sheet) -> Option<Vec<u8>> {
    let size = sheet.size();
    let scale = THUMBNAIL_SIDE / size.width().max(size.height()) as f32;
    draw_scaled(sheet, scale)
}

fn draw_scaled(sheet: Sheet, scale: f32) -> Option<Vec<u8>> {
    thread::spawn(move || png_of(&sheet, scale))
        .join()
        .ok()
        .flatten()
}

fn png_of(sheet: &Sheet, scale: f32) -> Option<Vec<u8>> {
    let size = sheet.size();
    let side = |length: u32| (length as f32 * scale).round().max(1.) as i32;
    let mut surface = surfaces::raster_n32_premul((side(size.width()), side(size.height())))?;
    let background = sheet.background();
    surface.canvas().clear(Color::from_rgb(
        background.red(),
        background.green(),
        background.blue(),
    ));
    draw_sheet(
        surface.canvas(),
        sheet,
        scale,
        &Resources::with_system_fonts(),
    );
    let png = surface
        .image_snapshot()
        .encode(None, EncodedImageFormat::PNG, None)?;
    Some(png.as_bytes().to_vec())
}
