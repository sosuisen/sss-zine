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

pub(crate) fn draw_svg(svg: &str, (width, height): (u32, u32)) -> Option<ImageHandle> {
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
