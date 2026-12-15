use std::thread;

use freya::prelude::*;
use freya_testing::TestingRunner;
use sss_zine_core::{Object, Sheet};

use crate::drawing_picture::DrawingPictures;
use crate::objects::{
    ImageHandles, background_image_view, drawing_view, image_view, object_layer, sheet_paper,
    text_paragraph,
};

const PNG_SCALE: f32 = 1.;

pub(crate) fn draw_sheet_png(sheet: Sheet) -> Option<Vec<u8>> {
    thread::spawn(move || {
        let size = sheet.size();
        let handles = ImageHandles::default();
        handles.show(&sheet);
        let pictures = DrawingPictures::default();
        pictures.show(&sheet, PNG_SCALE);
        let (mut runner, ()) = TestingRunner::new(
            move || sheet_picture(&sheet, &handles, &pictures),
            (size.width() as f32, size.height() as f32).into(),
            |_| (),
            f64::from(PNG_SCALE),
        );
        runner.render().as_bytes().to_vec()
    })
    .join()
    .ok()
}

fn sheet_picture(sheet: &Sheet, handles: &ImageHandles, pictures: &DrawingPictures) -> Rect {
    sheet_paper(sheet, PNG_SCALE)
        .maybe_child(background_image_view(sheet, handles, PNG_SCALE))
        .children(sheet.objects().iter().enumerate().map(|(index, object)| {
            let layer = object_layer(index);
            match object {
                Object::Image(image) => image_view(image, handles.of(image), PNG_SCALE, layer),
                Object::Text(text) => text_paragraph(text, PNG_SCALE, layer).into_element(),
                Object::Drawing(drawing) => {
                    drawing_view(drawing, pictures.of(drawing), PNG_SCALE, layer)
                }
            }
        }))
}
