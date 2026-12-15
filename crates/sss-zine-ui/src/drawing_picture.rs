use std::{cell::RefCell, collections::HashMap, mem, rc::Rc};

use freya::{
    elements::image::ImageHandle,
    engine::prelude::{
        FontMgr, raster_n32_premul,
        svg::{
            Dom, PreserveAspectRatio,
            preserve_aspect_ratio::{Align, Scale},
        },
    },
    prelude::Bytes,
};
use sss_zine_core::{DrawingObject, Object, ObjectId, Sheet};

struct Picture {
    svg: String,
    size: (u32, u32),
    handle: Option<ImageHandle>,
}

#[derive(Clone, Default)]
pub(crate) struct DrawingPictures(Rc<RefCell<HashMap<ObjectId, Picture>>>);

impl DrawingPictures {
    pub(crate) fn show(&self, sheet: &Sheet, scale: f32) {
        let mut pictures = self.0.borrow_mut();
        let mut old = mem::take(&mut *pictures);
        *pictures = sheet
            .objects()
            .iter()
            .filter_map(Object::as_drawing)
            .filter_map(|drawing| {
                let svg = drawing.svg()?;
                let size = picture_size(drawing, scale);
                let picture = old
                    .remove(&drawing.id())
                    .filter(|picture| picture.svg == svg && picture.size == size)
                    .unwrap_or_else(|| Picture {
                        svg: svg.to_owned(),
                        size,
                        handle: draw_svg(svg, size),
                    });
                Some((drawing.id(), picture))
            })
            .collect();
    }

    pub(crate) fn of(&self, drawing: &DrawingObject) -> Option<ImageHandle> {
        self.0
            .borrow()
            .get(&drawing.id())
            .and_then(|picture| picture.handle.clone())
    }
}

const MAX_PICTURE_PIXELS: f32 = 2048. * 2048.;

fn picture_size(drawing: &DrawingObject, scale: f32) -> (u32, u32) {
    let (width, height) = (
        drawing.width() as f32 * scale,
        drawing.height() as f32 * scale,
    );
    let shrink = (MAX_PICTURE_PIXELS / (width * height)).sqrt().min(1.);
    let side = |length: f32| (length * shrink).ceil().max(1.) as u32;
    (side(width), side(height))
}

fn draw_svg(svg: &str, (width, height): (u32, u32)) -> Option<ImageHandle> {
    let dom = Dom::from_str(svg, FontMgr::empty()).ok()?;
    let mut root = dom.root();
    let size = Some(root.intrinsic_size()).filter(|size| !size.is_empty())?;
    root.set_preserve_aspect_ratio(PreserveAspectRatio::new(Align::None, Scale::Meet));
    let mut surface = raster_n32_premul((width as i32, height as i32))?;
    let canvas = surface.canvas();
    canvas.scale((width as f32 / size.width, height as f32 / size.height));
    dom.render(canvas);
    Some(ImageHandle::new(surface.image_snapshot(), Bytes::new()))
}
