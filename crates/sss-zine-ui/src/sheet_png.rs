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

const PNG_SCALE: f32 = 1.;

pub(crate) fn draw_sheet_png(sheet: Sheet) -> Option<Vec<u8>> {
    thread::spawn(move || {
        let size = sheet.size();
        let handles = ImageHandles::default();
        handles.show(&sheet, None);
        let (mut runner, ()) = TestingRunner::new(
            move || sheet_picture(&sheet, &handles),
            (size.width() as f32, size.height() as f32).into(),
            |_| (),
            f64::from(PNG_SCALE),
        );
        runner.render().as_bytes().to_vec()
    })
    .join()
    .ok()
}

fn sheet_picture(sheet: &Sheet, handles: &ImageHandles) -> Rect {
    sheet_paper(sheet, PNG_SCALE)
        .maybe_child(background_image_view(sheet, handles, PNG_SCALE))
        .children(sheet.objects().iter().enumerate().map(|(index, object)| {
            let layer = object_layer(index);
            let element = match object {
                Object::Image(image) => image_view(image, handles.of(image), PNG_SCALE, layer),
                Object::Text(text) => text_paragraph(text, PNG_SCALE, layer).into_element(),
                Object::Drawing(drawing) => {
                    let painter =
                        handles.painter_of(drawing, Place::Sheet, BitmapLimit::in_png(sheet));
                    drawing_view(drawing, painter, PNG_SCALE, layer)
                }
            };
            with_look(element, Look::of(object, sheet.size(), PNG_SCALE))
        }))
}
