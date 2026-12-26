use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    mem,
    rc::Rc,
    sync::Arc,
};

use skia_safe::{
    Canvas, ClipOp, Codec, Data, FilterMode, FontMgr, ISize, Image, ImageInfo, MipmapMode, Paint,
    Picture, PictureRecorder, Rect, SamplingOptions, Size, Surface, Typeface,
    resources::{
        ImageAsset, ResourceProvider,
        helpers::{ResourceKind, identify_resource_kind},
    },
    surfaces,
    svg::{
        Dom, PreserveAspectRatio,
        preserve_aspect_ratio::{Align, Scale},
    },
};
use sss_zine_document::{DrawingObject, Object, ObjectId, Sheet};

const SCREEN_MAX_PIXELS: f32 = 2048. * 2048.;
const LIGHT_AMOUNT: u32 = 500;
const LIGHT_TOTAL: u64 = 2500;

#[derive(Clone, Copy)]
pub(crate) struct BitmapLimit {
    pixels: f32,
    is_kept: bool,
    is_used: bool,
}

impl BitmapLimit {
    pub(crate) fn of_one_object() -> Self {
        Self {
            pixels: SCREEN_MAX_PIXELS,
            is_kept: true,
            is_used: true,
        }
    }

    pub(crate) fn of_sheet(sheet: &Sheet) -> Self {
        let size = sheet.size();
        Self {
            pixels: size.width() as f32 * size.height() as f32,
            is_kept: true,
            is_used: true,
        }
    }

    pub(crate) fn of_png(sheet: &Sheet, scale: f32) -> Self {
        let enlarged = scale.max(1.);
        Self {
            pixels: Self::of_sheet(sheet).pixels * enlarged * enlarged,
            is_kept: false,
            is_used: true,
        }
    }

    pub(crate) fn no_bitmap() -> Self {
        Self {
            pixels: 0.,
            is_kept: false,
            is_used: false,
        }
    }

    fn bitmap_size(self, (width, height): (f32, f32)) -> (i32, i32) {
        let shrink = (self.pixels / (width * height)).sqrt().min(1.);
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
enum Place {
    Sheet,
    Thumbnail,
}

struct Drawn {
    svg: Arc<str>,
    painting: Option<Rc<Painting>>,
}

struct Painting {
    picture: Picture,
    size: Size,
    amount: u32,
    is_light: Cell<bool>,
    bitmaps: RefCell<HashMap<Place, Image>>,
}

#[derive(Default)]
pub(crate) struct Drawings {
    drawn: RefCell<HashMap<ObjectId, Drawn>>,
    resized: Cell<Option<ObjectId>>,
}

impl Drawings {
    pub(crate) fn keep_only(&self, sheet: &Sheet) {
        let mut pictures = self.drawn.borrow_mut();
        let mut old = mem::take(&mut *pictures);
        *pictures = sheet
            .objects()
            .iter()
            .filter_map(Object::as_drawing)
            .filter_map(|drawing| {
                let svg = drawing.shared_svg()?;
                let drawn = old
                    .remove(&drawing.id())
                    .filter(|drawn| is_same(&drawn.svg, svg))
                    .unwrap_or_else(|| Drawn::read(drawing, svg));
                Some((drawing.id(), drawn))
            })
            .collect();
        mark_light(
            pictures
                .values()
                .filter_map(|drawn| drawn.painting.as_deref()),
        );
    }

    pub(crate) fn hold_bitmap_of(&self, resized: Option<ObjectId>) {
        self.resized.set(resized);
    }

    pub(crate) fn draw(
        &self,
        canvas: &Canvas,
        drawing: &DrawingObject,
        frame: Rect,
        limit: BitmapLimit,
    ) {
        let Some(painting) = self.painting_of(drawing) else {
            return;
        };
        canvas.save();
        canvas.clip_rect(frame, ClipOp::Intersect, true);
        canvas.translate((frame.left, frame.top));
        let area = (frame.width(), frame.height());
        painting.paint(
            canvas,
            Place::Sheet,
            (area, area),
            self.size_for(drawing, limit),
        );
        canvas.restore();
    }

    pub(crate) fn draw_thumbnail(
        &self,
        canvas: &Canvas,
        drawing: &DrawingObject,
        size: (f32, f32),
        pixel_scale: f32,
    ) {
        let Some(painting) = self.painting_of(drawing) else {
            return;
        };
        let area = fitted((drawing.width() as f32, drawing.height() as f32), size);
        let pixels = (area.0 * pixel_scale, area.1 * pixel_scale);
        let size = self.size_for(drawing, BitmapLimit::of_one_object());
        painting.paint(canvas, Place::Thumbnail, (area, pixels), size);
    }

    pub(crate) fn has_picture(&self, drawing: &DrawingObject) -> bool {
        self.painting_of(drawing).is_some()
    }

    fn size_for(&self, drawing: &DrawingObject, limit: BitmapLimit) -> BitmapSize {
        BitmapSize {
            limit,
            is_kept: self.resized.get() == Some(drawing.id()),
        }
    }

    fn painting_of(&self, drawing: &DrawingObject) -> Option<Rc<Painting>> {
        let svg = drawing.shared_svg()?;
        let mut drawn = self.drawn.borrow_mut();
        let known = drawn
            .get(&drawing.id())
            .filter(|drawn| is_same(&drawn.svg, svg));
        if let Some(known) = known {
            return known.painting.clone();
        }
        let read = Drawn::read(drawing, svg);
        let painting = read.painting.clone();
        drawn.insert(drawing.id(), read);
        painting
    }
}

impl Drawn {
    fn read(drawing: &DrawingObject, svg: &Arc<str>) -> Self {
        Self {
            svg: Arc::clone(svg),
            painting: read_svg(drawing, svg).map(Rc::new),
        }
    }
}

fn is_same(known: &Arc<str>, svg: &Arc<str>) -> bool {
    Arc::ptr_eq(known, svg) || known == svg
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
        canvas: &Canvas,
        place: Place,
        (area, pixels): ((f32, f32), (f32, f32)),
        size: BitmapSize,
    ) {
        if pixels.0 < 1. || pixels.1 < 1. {
            return;
        }
        if !size.limit.is_used || (place == Place::Sheet && self.is_light.get()) {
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
        if !size.limit.is_kept {
            self.paint_part_on_the_canvas(canvas, (width, height), pixels, size.limit);
            return;
        }
        if let Some(bitmap) = self.bitmap(canvas, place, pixels, size) {
            paste(canvas, &bitmap, Rect::from_wh(width, height));
        }
    }

    fn paint_part_on_the_canvas(
        &self,
        canvas: &Canvas,
        (width, height): (f32, f32),
        pixels: (f32, f32),
        limit: BitmapLimit,
    ) {
        let Some(shown) = shown_part(canvas) else {
            return;
        };
        let (bitmap_width, bitmap_height) = limit.bitmap_size(pixels);
        let ratio = (bitmap_width as f32 / width, bitmap_height as f32 / height);
        let left = ((shown.left * ratio.0).floor() as i32 - 1).max(0);
        let top = ((shown.top * ratio.1).floor() as i32 - 1).max(0);
        let right = ((shown.right * ratio.0).ceil() as i32 + 1).min(bitmap_width);
        let bottom = ((shown.bottom * ratio.1).ceil() as i32 + 1).min(bitmap_height);
        let part = (right - left, bottom - top);
        let Some(mut surface) = surfaces::raster_n32_premul(part) else {
            return;
        };
        #[cfg(feature = "testing")]
        counts::count_bitmap(part);
        let bitmap = self.drawn_on(&mut surface, (bitmap_width, bitmap_height), (left, top));
        drop(surface);
        paste(
            canvas,
            &bitmap,
            Rect::from_ltrb(
                left as f32 / ratio.0,
                top as f32 / ratio.1,
                right as f32 / ratio.0,
                bottom as f32 / ratio.1,
            ),
        );
    }

    fn drawn_on(
        &self,
        surface: &mut Surface,
        (width, height): (i32, i32),
        (left, top): (i32, i32),
    ) -> Image {
        let canvas = surface.canvas();
        canvas.translate((-left as f32, -top as f32));
        canvas.scale((
            width as f32 / self.size.width,
            height as f32 / self.size.height,
        ));
        canvas.draw_picture(&self.picture, None, None);
        surface.image_snapshot()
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
        counts::count_bitmap((width, height));
        let info = ImageInfo::new_n32_premul((width, height), None);
        let mut surface = canvas
            .new_surface(&info, None)
            .or_else(|| surfaces::raster_n32_premul((width, height)))?;
        let bitmap = self.drawn_on(&mut surface, (width, height), (0, 0));
        bitmaps.insert(place, bitmap.clone());
        Some(bitmap)
    }
}

fn paste(canvas: &Canvas, bitmap: &Image, place: Rect) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    canvas.draw_image_rect_with_sampling_options(
        bitmap,
        None,
        place,
        SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
        &paint,
    );
}

fn shown_part(canvas: &Canvas) -> Option<Rect> {
    let device = canvas.device_clip_bounds()?;
    let to_local = canvas.local_to_device_as_3x3().invert()?;
    Some(to_local.map_rect(Rect::from(device)).0)
}

#[cfg(feature = "gpu")]
fn is_usable_on(bitmap: &Image, canvas: &Canvas) -> bool {
    match canvas.recording_context() {
        Some(mut context) => bitmap.is_valid(Some(context.as_recorder())),
        None => !bitmap.is_texture_backed(),
    }
}

#[cfg(not(feature = "gpu"))]
fn is_usable_on(_bitmap: &Image, _canvas: &Canvas) -> bool {
    true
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
        pub(super) static BITMAP_PIXELS: Cell<u64> = const { Cell::new(0) };
    }

    pub(super) fn count_bitmap((width, height): (i32, i32)) {
        BITMAP_DRAWS.set(BITMAP_DRAWS.get() + 1);
        BITMAP_PIXELS.set(BITMAP_PIXELS.get() + (width as u64) * (height as u64));
    }

    /// Returns the number of pixels of all the bitmaps of drawing objects that this thread has
    /// drawn.
    pub fn bitmap_pixels() -> u64 {
        BITMAP_PIXELS.get()
    }

    /// Returns how many times this thread has drawn the bitmap of a drawing object.
    pub fn bitmap_draws() -> usize {
        BITMAP_DRAWS.get()
    }

    /// Returns how many times this thread has painted a drawing object straight onto a canvas.
    pub fn direct_paints() -> usize {
        DIRECT_PAINTS.get()
    }

    /// Returns how many times this thread has read the SVG of a drawing object.
    pub fn svg_reads() -> usize {
        SVG_READS.get()
    }
}

#[cfg(feature = "testing")]
pub use counts::{bitmap_draws, bitmap_pixels, direct_paints, svg_reads};

fn read_svg(drawing: &DrawingObject, svg: &str) -> Option<Painting> {
    #[cfg(feature = "testing")]
    counts::SVG_READS.set(counts::SVG_READS.get() + 1);
    let amount = drawing.svg_amount()?;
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

#[cfg(test)]
mod tests {
    use skia_safe::{Rect, surfaces};
    use sss_zine_document::{DrawingObject, Frame, Object, ObjectId, RgbColor, Sheet, SheetSize};

    use super::{BitmapLimit, Drawings};

    fn heavy_drawing() -> DrawingObject {
        let rects: String = (0..600)
            .map(|index| {
                format!(
                    r#"<rect x="{}" width="1" height="10" fill="red"/>"#,
                    index % 10
                )
            })
            .collect();
        DrawingObject::new(
            ObjectId::new(1),
            "sample/shape.wasm".to_owned(),
            1,
            Vec::new(),
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10">{rects}</svg>"#
            ),
            Frame::whole(0, 0, 100, 100),
        )
    }

    fn held_bitmaps(limit: impl Fn(&Sheet) -> BitmapLimit) -> usize {
        let drawing = heavy_drawing();
        let sheet = Sheet::new(
            SheetSize::new(100, 100).unwrap(),
            vec![Object::Drawing(drawing.clone())],
            RgbColor::WHITE,
            None,
        );
        let drawings = Drawings::default();
        drawings.keep_only(&sheet);
        let mut surface = surfaces::raster_n32_premul((100, 100)).unwrap();
        drawings.draw(
            surface.canvas(),
            &drawing,
            Rect::from_wh(100., 100.),
            limit(&sheet),
        );
        drawings
            .drawn
            .borrow()
            .values()
            .filter_map(|drawn| drawn.painting.as_ref())
            .map(|painting| painting.bitmaps.borrow().len())
            .sum()
    }

    // PNGの書き出しでは、重い描画オブジェクトのビットマップは、台紙に重ねたあと持ち続けない。画面のために台紙を描くときは、描き直さずに済むように持つ。
    #[test]
    fn png_export_does_not_keep_the_bitmap_of_a_drawing() {
        assert_eq!(held_bitmaps(|sheet| BitmapLimit::of_png(sheet, 1.)), 0);
        assert_eq!(held_bitmaps(BitmapLimit::of_sheet), 1);
    }
}
