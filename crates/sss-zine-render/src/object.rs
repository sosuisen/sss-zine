use skia_safe::{
    BlendMode as SkBlendMode, Canvas, ClipOp, Color, Paint, Rect, canvas::SaveLayerRec,
};
use sss_zine_document::{BlendMode, Object, Opacity, Rotation, Sheet};

use crate::{drawings::BitmapLimit, resources::Resources};

/// Draws one object on the canvas, as it looks on the sheet.
///
/// The top left corner of the sheet is the origin of the canvas. `scale` is the number of
/// pixels of the canvas for one pixel of the sheet. The object is turned around the center of
/// its frame, mirrored, and mixed with what is on the canvas by its opacity and its blend
/// mode. A hidden object is drawn too. An image and a drawing object are not drawn outside
/// their frame. A text is drawn also past the height of its frame (ADR 007).
///
/// A heavy drawing object is drawn through a bitmap (ADR 015). The bitmap has the ratio of the
/// frame, and at most as many pixels as a square of 2048×2048 pixels. A frame with more pixels
/// on the canvas shows the bitmap enlarged.
///
/// The canvas must finish drawing before `resources` is dropped, because the images borrow the
/// pixels that `resources` holds. Play back a recording canvas, and flush a GPU canvas, first.
pub fn draw_object(canvas: &Canvas, object: &Object, scale: f32, resources: &Resources) {
    draw_limited(
        canvas,
        object,
        scale,
        resources,
        BitmapLimit::of_one_object(),
    );
}

/// Draws a sheet on the canvas: its background color, its background image, and its objects.
///
/// The top left corner of the sheet is the origin of the canvas. `scale` is the number of
/// pixels of the canvas for one pixel of the sheet. The visible objects are drawn in their
/// stacking order from the bottom, as [`draw_object`] draws them. Nothing is drawn outside
/// the sheet.
///
/// A heavy drawing object is drawn through a bitmap. The bitmap has the ratio of the frame, and
/// at most as many pixels as the sheet has at a scale of 1. A frame with more pixels on the
/// canvas shows the bitmap enlarged.
///
/// The canvas must finish drawing before `resources` is dropped, because the images borrow the
/// pixels that `resources` holds. Play back a recording canvas, and flush a GPU canvas, first.
pub fn draw_sheet(canvas: &Canvas, sheet: &Sheet, scale: f32, resources: &Resources) {
    draw_sheet_limited(
        canvas,
        sheet,
        scale,
        resources,
        BitmapLimit::of_sheet(sheet),
    );
}

pub(crate) fn draw_sheet_limited(
    canvas: &Canvas,
    sheet: &Sheet,
    scale: f32,
    resources: &Resources,
    limit: BitmapLimit,
) {
    resources.prepare(sheet);
    let size = sheet.size();
    let paper = Rect::from_wh(size.width() as f32 * scale, size.height() as f32 * scale);
    let background = sheet.background();
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(Color::from_rgb(
        background.red(),
        background.green(),
        background.blue(),
    ));
    let count = canvas.save();
    canvas.clip_rect(paper, ClipOp::Intersect, true);
    canvas.draw_rect(paper, &paint);
    if let Some(image) = sheet.background_image() {
        let frame = image.frame(size);
        resources.images.draw(
            canvas,
            (image.pixel_width(), image.pixel_height()),
            image.pixels(),
            Rect::from_xywh(
                frame.x as f32 * scale,
                frame.y as f32 * scale,
                frame.width as f32 * scale,
                frame.height as f32 * scale,
            ),
        );
    }
    for object in sheet.objects().iter().filter(|object| object.is_visible()) {
        draw_limited(canvas, object, scale, resources, limit);
    }
    canvas.restore_to_count(count);
}

fn draw_limited(
    canvas: &Canvas,
    object: &Object,
    scale: f32,
    resources: &Resources,
    limit: BitmapLimit,
) {
    let frame = Rect::from_xywh(
        object.x() as f32 * scale,
        object.y() as f32 * scale,
        object.width() as f32 * scale,
        object.height() as f32 * scale,
    );
    let center = frame.center();
    let count = canvas.save();
    if object.rotation() != Rotation::ZERO {
        canvas.rotate(object.rotation().degrees() as f32, Some(center));
    }
    let (horizontal, vertical) = (
        object.is_flipped_horizontally(),
        object.is_flipped_vertically(),
    );
    if horizontal || vertical {
        let sign = |is_flipped: bool| if is_flipped { -1. } else { 1. };
        canvas.translate(center);
        canvas.scale((sign(horizontal), sign(vertical)));
        canvas.translate(-center);
    }
    if object.opacity() != Opacity::FULL || object.blend() != BlendMode::Normal {
        open_layer(canvas, object, frame);
    }
    match object {
        Object::Image(image) => resources.images.draw(
            canvas,
            (image.pixel_width(), image.pixel_height()),
            image.pixels(),
            frame,
        ),
        Object::Text(text) => resources
            .text_layout(text, scale)
            .draw(canvas, (frame.left, frame.top)),
        Object::Drawing(drawing) => resources.drawings.draw(canvas, drawing, frame, limit),
    }
    canvas.restore_to_count(count);
}

fn open_layer(canvas: &Canvas, object: &Object, frame: Rect) {
    let mut paint = Paint::default();
    paint.set_alpha_f(object.opacity().get() as f32 / Opacity::MAX as f32);
    paint.set_blend_mode(match object.blend() {
        BlendMode::Normal => SkBlendMode::SrcOver,
        BlendMode::Multiply => SkBlendMode::Multiply,
        BlendMode::Screen => SkBlendMode::Screen,
    });
    let layer = SaveLayerRec::default().paint(&paint);
    let layer = if object.as_text().is_none() {
        layer.bounds(&frame)
    } else {
        layer
    };
    canvas.save_layer(&layer);
}
