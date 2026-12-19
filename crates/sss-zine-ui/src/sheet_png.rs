use std::thread;

use freya::prelude::*;
use freya_testing::TestingRunner;
use sss_zine_core::{Object, Sheet};

use crate::drawing_picture::{BitmapLimit, Place};
use crate::object_look::{Look, with_look};
use crate::objects::{
    ImageHandles, background_image_view, drawing_view, image_view, object_layer, sheet_paper,
    text_paragraph,
};
use crate::rgb::color_of;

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
    thread::spawn(move || {
        let size = sheet.size();
        let handles = ImageHandles::default();
        handles.show(&sheet, None);
        let (mut runner, ()) = TestingRunner::new(
            move || {
                rect()
                    .width(Size::fill())
                    .height(Size::fill())
                    .background(color_of(sheet.background()))
                    .child(sheet_picture(&sheet, &handles, scale))
            },
            (
                (size.width() as f32 * scale).round().max(1.),
                (size.height() as f32 * scale).round().max(1.),
            )
                .into(),
            |_| (),
            1.,
        );
        runner.render().as_bytes().to_vec()
    })
    .join()
    .ok()
}

fn sheet_picture(sheet: &Sheet, handles: &ImageHandles, scale: f32) -> Rect {
    sheet_paper(sheet, scale)
        .maybe_child(background_image_view(sheet, handles, scale))
        .children(
            sheet
                .objects()
                .iter()
                .enumerate()
                .filter(|(_, object)| object.is_visible())
                .map(|(index, object)| {
                    let layer = object_layer(index);
                    let element = match object {
                        Object::Image(image) => {
                            image_view(image, handles.of(image), scale, layer).into_element()
                        }
                        Object::Text(text) => text_paragraph(text, scale, layer).into_element(),
                        Object::Drawing(drawing) => {
                            let painter = handles.painter_of(
                                drawing,
                                Place::Sheet,
                                BitmapLimit::in_png(sheet),
                            );
                            drawing_view(drawing, painter, scale, layer).into_element()
                        }
                    };
                    with_look(element, Look::of(object, sheet.size(), scale))
                }),
        )
}
