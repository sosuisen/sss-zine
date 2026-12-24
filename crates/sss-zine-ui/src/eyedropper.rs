use std::{cell::RefCell, rc::Rc};

use color_picker::{Eyedropper as SharedEyedropper, with_eyedropper_cursor};
use freya::prelude::*;
use skia_safe::{AlphaType, Canvas, ColorType, ImageInfo};

use crate::{floating_dialog::LAYER as DIALOG_LAYER, location_of};

const PICK_LAYER: i16 = DIALOG_LAYER - 1;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Eyedropper {
    shared: SharedEyedropper,
    sight: State<Sight>,
}

impl Eyedropper {
    pub(crate) fn new() -> Self {
        Self {
            shared: SharedEyedropper::use_new(),
            sight: use_state(Sight::default),
        }
    }

    pub(crate) fn provide(self) -> Self {
        let _ = self.shared.provide();
        use_provide_context(move || self)
    }

    pub(crate) fn is_picking(self) -> bool {
        self.shared.is_picking()
    }

    pub(crate) fn pick_layer(self, sheet: Option<Area>) -> Option<Rect> {
        let sight = self.sight.peek().clone();
        sight.forget();
        let (watcher, hoverer, taker) = (sight.clone(), sight.clone(), sight);
        let shared = self.shared;
        self.is_picking().then(|| {
            with_eyedropper_cursor(
                rect()
                    .layer(PICK_LAYER)
                    .position(Position::new_global().top(0.).left(0.))
                    .width(Size::window_percent(100.))
                    .height(Size::window_percent(100.))
                    .background(RenderCallback::new(move |context| {
                        watcher.look(context, sheet);
                    }))
                    .on_pointer_move(move |event: Event<PointerEventData>| {
                        shared.hover(hoverer.color_at(location_of(&event)));
                    })
                    .on_pointer_leave(move |_| shared.hover(None))
                    .on_pointer_down(move |event: Event<PointerEventData>| {
                        event.stop_propagation();
                        event.prevent_default();
                        if !event.is_primary() {
                            return;
                        }
                        if let Some(color) = taker.color_at(location_of(&event)) {
                            shared.take(color);
                        }
                    }),
            )
        })
    }
}

#[derive(Clone, Default)]
struct Sight(Rc<RefCell<Option<Seen>>>);

impl Sight {
    fn forget(&self) {
        self.0.borrow_mut().take();
    }

    fn look(&self, context: &mut FillRenderContext, sheet: Option<Area>) {
        let RenderTarget::Background { canvas, .. } = &context.target else {
            return;
        };
        let scale = context.scale_factor as f32;
        let mut kept = self.0.borrow_mut();
        if kept.as_ref().is_none_or(|seen| seen.scale != scale) {
            *kept = sheet.and_then(|sheet| Seen::read(canvas, sheet, scale));
        }
    }

    fn color_at(&self, at: (f32, f32)) -> Option<Color> {
        self.0.borrow().as_ref()?.color_at(at)
    }
}

struct Seen {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    scale: f32,
    pixels: Vec<u8>,
}

impl Seen {
    fn read(canvas: &Canvas, area: Area, scale: f32) -> Option<Self> {
        #[cfg(feature = "testing")]
        counts::SHEET_READS.set(counts::SHEET_READS.get() + 1);
        let area = area.scale(scale, scale).round_in().to_i32();
        let (width, height) = (area.width(), area.height());
        let row = usize::try_from(width).ok()? * 4;
        let mut pixels = vec![0; row * usize::try_from(height).ok()?];
        let info = ImageInfo::new(
            (width, height),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            None,
        );
        canvas
            .read_pixels(&info, &mut pixels, row, (area.min_x(), area.min_y()))
            .then_some(Self {
                left: area.min_x(),
                top: area.min_y(),
                width,
                height,
                scale,
                pixels,
            })
    }

    fn color_at(&self, at: (f32, f32)) -> Option<Color> {
        let x = (at.0 * self.scale).floor() as i32 - self.left;
        let y = (at.1 * self.scale).floor() as i32 - self.top;
        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return None;
        }
        let start = usize::try_from((y * self.width + x) * 4).ok()?;
        let pixel = self.pixels.get(start..start + 3)?;
        Some(Color::from_rgb(pixel[0], pixel[1], pixel[2]))
    }
}

#[cfg(feature = "testing")]
mod counts {
    use std::cell::Cell;

    thread_local! {
        pub(super) static SHEET_READS: Cell<usize> = const { Cell::new(0) };
    }

    /// Returns how many times the eyedroppers on this thread have read the pixels of the sheet
    /// back from the screen.
    pub fn sheet_reads() -> usize {
        SHEET_READS.get()
    }
}

#[cfg(feature = "testing")]
pub use counts::sheet_reads;
