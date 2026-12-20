use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    mem,
    rc::Rc,
};

use drawing_function_api::check_svg_limits;
use freya::{
    engine::prelude::{
        raster_n32_premul,
        svg::{
            Dom, PreserveAspectRatio,
            preserve_aspect_ratio::{Align, Scale},
        },
    },
    prelude::{FillRenderContext, RenderCallback, RenderTarget},
};
use skia_safe::{
    Canvas, Codec, Data, FilterMode, FontMgr, ISize, Image, ImageInfo, MipmapMode, Paint, Picture,
    PictureRecorder, Rect, SamplingOptions, Size, Typeface,
    resources::{
        ImageAsset, ResourceProvider,
        helpers::{ResourceKind, identify_resource_kind},
    },
};
use sss_zine_document::{DrawingObject, Object, ObjectId, Sheet};

const SCREEN_MAX_PIXELS: f32 = 2048. * 2048.;
const LIGHT_AMOUNT: u32 = 500;
const LIGHT_TOTAL: u64 = 2500;

#[derive(Clone, Copy)]
pub(crate) struct BitmapLimit(f32);

impl BitmapLimit {
    pub(crate) fn on_screen() -> Self {
        Self(SCREEN_MAX_PIXELS)
    }

    pub(crate) fn in_png(sheet: &Sheet) -> Self {
        let size = sheet.size();
        Self(size.width() as f32 * size.height() as f32)
    }

    fn bitmap_size(self, (width, height): (f32, f32)) -> (i32, i32) {
        let shrink = (self.0 / (width * height)).sqrt().min(1.);
        let side = |length: f32| (length * shrink).ceil().max(1.) as i32;
        (side(width), side(height))
    }
}

#[derive(Clone, Copy)]
struct BitmapSize {
    limit: BitmapLimit,
    is_kept: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    Sheet,
    Thumbnail,
}

struct Drawn {
    svg: String,
    painting: Option<Rc<Painting>>,
}

struct Painting {
    picture: Picture,
    size: Size,
    amount: u32,
    is_light: Cell<bool>,
    bitmaps: RefCell<HashMap<Place, Image>>,
}

#[derive(Clone, Default)]
pub(crate) struct DrawingPictures {
    drawn: Rc<RefCell<HashMap<ObjectId, Drawn>>>,
    resized: Rc<Cell<Option<ObjectId>>>,
}

impl DrawingPictures {
    pub(crate) fn show(&self, sheet: &Sheet, resized: Option<ObjectId>) {
        self.resized.set(resized);
        let mut pictures = self.drawn.borrow_mut();
        let mut old = mem::take(&mut *pictures);
        *pictures = sheet
            .objects()
            .iter()
            .filter_map(Object::as_drawing)
            .filter_map(|drawing| {
                let svg = drawing.svg()?;
                let drawn = old
                    .remove(&drawing.id())
                    .filter(|drawn| drawn.svg == svg)
                    .unwrap_or_else(|| Drawn {
                        svg: svg.to_owned(),
                        painting: read_svg(svg).map(Rc::new),
                    });
                Some((drawing.id(), drawn))
            })
            .collect();
        mark_light(
            pictures
                .values()
                .filter_map(|drawn| drawn.painting.as_deref()),
        );
    }

    pub(crate) fn painter(
        &self,
        drawing: &DrawingObject,
        place: Place,
        limit: BitmapLimit,
    ) -> Option<RenderCallback> {
        let painting = self.drawn.borrow().get(&drawing.id())?.painting.clone()?;
        let frame = (drawing.width() as f32, drawing.height() as f32);
        let size = BitmapSize {
            limit,
            is_kept: self.resized.get() == Some(drawing.id()),
        };
        Some(RenderCallback::new(move |context| {
            painting.paint(context, place, frame, size);
        }))
    }
}

fn mark_light<'a>(paintings: impl Iterator<Item = &'a Painting> + Clone) {
    let total: u64 = paintings
        .clone()
        .filter(|painting| painting.amount <= LIGHT_AMOUNT)
        .map(|painting| u64::from(painting.amount))
        .sum();
    for painting in paintings {
        let is_light = painting.amount <= LIGHT_AMOUNT && total <= LIGHT_TOTAL;
        painting.is_light.set(is_light);
        if is_light {
            painting.bitmaps.borrow_mut().remove(&Place::Sheet);
        }
    }
}

impl Painting {
    fn paint(
        &self,
        context: &mut FillRenderContext,
        place: Place,
        frame: (f32, f32),
        size: BitmapSize,
    ) {
        let RenderTarget::Background { canvas, .. } = &context.target else {
            return;
        };
        let area = match place {
            Place::Sheet => (context.size.width, context.size.height),
            Place::Thumbnail => fitted(frame, (context.size.width, context.size.height)),
        };
        let scale = context.scale_factor as f32;
        let pixels = (area.0 * scale, area.1 * scale);
        if pixels.0 < 1. || pixels.1 < 1. {
            return;
        }
        if place == Place::Sheet && self.is_light.get() {
            self.paint_directly(canvas, area);
        } else {
            self.paint_through_bitmap(canvas, place, area, pixels, size);
        }
    }

    fn paint_directly(&self, canvas: &Canvas, (width, height): (f32, f32)) {
        #[cfg(feature = "testing")]
        counts::DIRECT_PAINTS.set(counts::DIRECT_PAINTS.get() + 1);
        canvas.save();
        canvas.clip_rect(Rect::from_wh(width, height), None, true);
        canvas.scale((width / self.size.width, height / self.size.height));
        canvas.draw_picture(&self.picture, None, None);
        canvas.restore();
    }

    fn paint_through_bitmap(
        &self,
        canvas: &Canvas,
        place: Place,
        (width, height): (f32, f32),
        pixels: (f32, f32),
        size: BitmapSize,
    ) {
        let Some(bitmap) = self.bitmap(canvas, place, pixels, size) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        canvas.draw_image_rect_with_sampling_options(
            &bitmap,
            None,
            Rect::from_wh(width, height),
            SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
            &paint,
        );
    }

    fn bitmap(
        &self,
        canvas: &Canvas,
        place: Place,
        pixels: (f32, f32),
        size: BitmapSize,
    ) -> Option<Image> {
        let (width, height) = size.limit.bitmap_size(pixels);
        let mut bitmaps = self.bitmaps.borrow_mut();
        if let Some(bitmap) = bitmaps
            .get(&place)
            .filter(|bitmap| size.is_kept || bitmap.dimensions() == ISize::new(width, height))
            .filter(|bitmap| is_usable_on(bitmap, canvas))
        {
            return Some(bitmap.clone());
        }
        #[cfg(feature = "testing")]
        counts::BITMAP_DRAWS.set(counts::BITMAP_DRAWS.get() + 1);
        let info = ImageInfo::new_n32_premul((width, height), None);
        let mut surface = canvas
            .new_surface(&info, None)
            .or_else(|| raster_n32_premul((width, height)))?;
        let bitmap_canvas = surface.canvas();
        bitmap_canvas.scale((
            width as f32 / self.size.width,
            height as f32 / self.size.height,
        ));
        bitmap_canvas.draw_picture(&self.picture, None, None);
        let bitmap = surface.image_snapshot();
        bitmaps.insert(place, bitmap.clone());
        Some(bitmap)
    }
}

fn is_usable_on(bitmap: &Image, canvas: &Canvas) -> bool {
    match canvas.recording_context() {
        Some(mut context) => bitmap.is_valid(Some(context.as_recorder())),
        None => !bitmap.is_texture_backed(),
    }
}

fn fitted((width, height): (f32, f32), (area_width, area_height): (f32, f32)) -> (f32, f32) {
    let ratio = (area_width / width).min(area_height / height);
    (width * ratio, height * ratio)
}

#[cfg(feature = "testing")]
mod counts {
    use std::cell::Cell;

    thread_local! {
        pub(super) static SVG_READS: Cell<usize> = const { Cell::new(0) };
        pub(super) static BITMAP_DRAWS: Cell<usize> = const { Cell::new(0) };
        pub(super) static DIRECT_PAINTS: Cell<usize> = const { Cell::new(0) };
    }

    /// Returns how many times the screens on this thread have drawn the bitmap of a drawing object.
    pub fn bitmap_draws() -> usize {
        BITMAP_DRAWS.get()
    }

    /// Returns how many times the screens on this thread have painted a drawing object straight
    /// onto the canvas of the window.
    pub fn direct_paints() -> usize {
        DIRECT_PAINTS.get()
    }

    /// Returns how many times the screens on this thread have read the SVG of a drawing object.
    pub fn svg_reads() -> usize {
        SVG_READS.get()
    }
}

#[cfg(feature = "testing")]
pub use counts::{bitmap_draws, direct_paints, svg_reads};

fn read_svg(svg: &str) -> Option<Painting> {
    #[cfg(feature = "testing")]
    counts::SVG_READS.set(counts::SVG_READS.get() + 1);
    let amount = check_svg_limits(svg).ok()?;
    let dom = Dom::from_str(svg, EmbeddedImages).ok()?;
    let mut root = dom.root();
    let size = Some(root.intrinsic_size()).filter(|size| !size.is_empty())?;
    root.set_preserve_aspect_ratio(PreserveAspectRatio::new(Align::None, Scale::Meet));
    let mut recorder = PictureRecorder::new();
    dom.render(recorder.begin_recording(Rect::from_size(size), false));
    Some(Painting {
        picture: recorder.finish_recording_as_picture(None)?,
        size,
        amount,
        is_light: Cell::new(false),
        bitmaps: RefCell::default(),
    })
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
