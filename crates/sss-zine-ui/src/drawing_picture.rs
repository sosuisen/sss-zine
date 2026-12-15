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
use skia_safe::{
    Codec, Data, Typeface,
    resources::{
        ImageAsset, ResourceProvider,
        helpers::{ResourceKind, identify_resource_kind},
    },
};
use sss_zine_core::{DrawingObject, Object, ObjectId, Sheet};

struct Picture {
    svg: String,
    size: (u32, u32),
    handle: Option<ImageHandle>,
}

const SCREEN_MAX_PIXELS: f32 = 2048. * 2048.;

#[derive(Clone, Copy)]
pub(crate) struct PictureScale {
    scale: f32,
    max_pixels: f32,
}

impl PictureScale {
    pub(crate) fn on_screen(scale: f32) -> Self {
        Self {
            scale,
            max_pixels: SCREEN_MAX_PIXELS,
        }
    }

    pub(crate) fn in_png(sheet: &Sheet) -> Self {
        let size = sheet.size();
        Self {
            scale: 1.,
            max_pixels: size.width() as f32 * size.height() as f32,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct DrawingPictures(Rc<RefCell<HashMap<ObjectId, Picture>>>);

impl DrawingPictures {
    pub(crate) fn show(&self, sheet: &Sheet, scale: PictureScale) {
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

fn picture_size(
    drawing: &DrawingObject,
    PictureScale { scale, max_pixels }: PictureScale,
) -> (u32, u32) {
    let (width, height) = (
        drawing.width() as f32 * scale,
        drawing.height() as f32 * scale,
    );
    let shrink = (max_pixels / (width * height)).sqrt().min(1.);
    let side = |length: f32| (length * shrink).ceil().max(1.) as u32;
    (side(width), side(height))
}

fn draw_svg(svg: &str, (width, height): (u32, u32)) -> Option<ImageHandle> {
    let dom = Dom::from_str(svg, EmbeddedImages).ok()?;
    let mut root = dom.root();
    let size = Some(root.intrinsic_size()).filter(|size| !size.is_empty())?;
    root.set_preserve_aspect_ratio(PreserveAspectRatio::new(Align::None, Scale::Meet));
    let mut surface = raster_n32_premul((width as i32, height as i32))?;
    let canvas = surface.canvas();
    canvas.scale((width as f32 / size.width, height as f32 / size.height));
    dom.render(canvas);
    Some(ImageHandle::new(surface.image_snapshot(), Bytes::new()))
}

const MAX_IMAGE_PIXELS: i64 = 4096 * 4096;

struct EmbeddedImages;

impl ResourceProvider for EmbeddedImages {
    fn load(&self, resource_path: &str, resource_name: &str) -> Option<Data> {
        if !resource_name.starts_with("data:") || !resource_name.contains(',') {
            return None;
        }
        match identify_resource_kind(resource_path, resource_name) {
            ResourceKind::Base64(data) => Some(data),
            ResourceKind::DownloadFromUrl(_) => None,
        }
    }

    fn load_image_asset(
        &self,
        resource_path: &str,
        resource_name: &str,
        _resource_id: &str,
    ) -> Option<ImageAsset> {
        let data = self.load(resource_path, resource_name)?;
        let size = Codec::from_data(data.clone())?.dimensions();
        if i64::from(size.width) * i64::from(size.height) > MAX_IMAGE_PIXELS {
            return None;
        }
        ImageAsset::from_data(data, None)
    }

    fn load_typeface(&self, _name: &str, _url: &str) -> Option<Typeface> {
        None
    }

    fn font_mgr(&self) -> FontMgr {
        FontMgr::empty()
    }
}
