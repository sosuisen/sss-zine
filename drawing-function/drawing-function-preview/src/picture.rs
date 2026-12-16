use freya::{
    elements::image::ImageHandle,
    engine::prelude::{
        raster_n32_premul,
        svg::{
            Dom, PreserveAspectRatio,
            preserve_aspect_ratio::{Align, Scale},
        },
    },
    prelude::Bytes,
};
use skia_safe::{
    Codec, Data, FontMgr, Typeface,
    resources::{
        ImageAsset, ResourceProvider,
        helpers::{ResourceKind, identify_resource_kind},
    },
};

const MAX_IMAGE_PIXELS: i64 = 4096 * 4096;

pub(crate) fn draw_svg(svg: &str, (width, height): (u32, u32)) -> Option<ImageHandle> {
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
