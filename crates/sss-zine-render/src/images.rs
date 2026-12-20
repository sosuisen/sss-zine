use std::{cell::RefCell, collections::HashMap, sync::Arc};

use skia_safe::{
    AlphaType, Canvas, ClipOp, ColorType, Data, FilterMode, ISize, Image, ImageInfo, MipmapMode,
    Paint, Rect, SamplingOptions, images,
};
use sss_zine_document::{Object, Sheet};

struct Held {
    image: Image,
    _pixels: Arc<Vec<u8>>,
}

#[derive(Default)]
pub(crate) struct Images(RefCell<HashMap<usize, Held>>);

fn key_of(pixels: &Arc<Vec<u8>>) -> usize {
    Arc::as_ptr(pixels) as usize
}

impl Images {
    pub(crate) fn keep_only(&self, sheet: &Sheet) {
        let used: Vec<usize> = sheet
            .objects()
            .iter()
            .filter_map(Object::as_image)
            .map(|image| key_of(image.pixels()))
            .chain(sheet.background_image().map(|image| key_of(image.pixels())))
            .collect();
        self.0.borrow_mut().retain(|key, _| used.contains(key));
    }

    pub(crate) fn draw(
        &self,
        canvas: &Canvas,
        (width, height): (u32, u32),
        pixels: &Arc<Vec<u8>>,
        frame: Rect,
    ) {
        let Some(image) = self.image_of(width, height, pixels) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        canvas.save();
        canvas.clip_rect(frame, ClipOp::Intersect, true);
        canvas.draw_image_rect_with_sampling_options(
            &image,
            None,
            frame,
            SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
            &paint,
        );
        canvas.restore();
    }

    fn image_of(&self, width: u32, height: u32, pixels: &Arc<Vec<u8>>) -> Option<Image> {
        let mut held = self.0.borrow_mut();
        if let Some(held) = held.get(&key_of(pixels)) {
            return Some(held.image.clone());
        }
        let row_bytes = (width as usize).checked_mul(4)?;
        if pixels.len() < row_bytes.checked_mul(height as usize)? {
            return None;
        }
        let info = ImageInfo::new(
            ISize::new(width as i32, height as i32),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            None,
        );
        // SAFETY: the image is held together with the `Arc` of the pixels that it reads,
        // and the pixels behind an `Arc` do not move or change.
        let data = unsafe { Data::new_bytes(pixels) };
        let image = images::raster_from_data(&info, data, row_bytes)?;
        held.insert(
            key_of(pixels),
            Held {
                image: image.clone(),
                _pixels: pixels.clone(),
            },
        );
        Some(image)
    }
}
