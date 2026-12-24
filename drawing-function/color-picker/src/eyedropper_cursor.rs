use std::rc::Rc;

use freya::prelude::*;
use skia_safe::{
    AlphaType, Canvas, Color as SkColor, ColorType, ImageInfo, Paint, PaintJoin, PaintStyle,
    Path as SkPath, Point, RRect, Rect as SkRect, surfaces,
};

use crate::window_cursor::{CursorPicture, WindowCursor};

const DRAWN_SIDE: f32 = 32.;
const TIP: (f32, f32) = (4., 28.);
const EDGE_WIDTH: f32 = 3.;

/// Shows the eyedropper cursor while the pointer is over a place where a color is picked.
///
/// The entry point provides it as a root context of the window
/// (`WindowConfig::with_root_context`), because only a window can show a cursor of its own
/// picture. Without it, the crosshair of the OS is shown there.
#[derive(Clone)]
pub struct EyedropperCursor(Rc<dyn Fn()>);

impl EyedropperCursor {
    /// Returns the eyedropper cursor that calls `show` to show its picture.
    pub fn new(show: impl Fn() + 'static) -> Self {
        Self(Rc::new(show))
    }

    /// Returns the eyedropper cursor that the window shows.
    #[must_use]
    pub fn of_window() -> Self {
        let cursor = WindowCursor::new(eyedropper_cursor_picture);
        Self::new(move || cursor.show())
    }
}

/// Returns `element` with the eyedropper cursor while the pointer is over it.
///
/// It takes the place of the cursor and of the pointer enter handler of `element`.
#[must_use]
pub fn with_eyedropper_cursor(element: Rect) -> Rect {
    element
        .cursor(CursorIcon::Crosshair)
        .on_pointer_enter(|_: Event<PointerEventData>| {
            if let Some(EyedropperCursor(show)) = try_consume_root_context::<EyedropperCursor>() {
                show();
            }
        })
}

/// Returns the picture of the eyedropper cursor, `side` pixels square.
///
/// The cursor is a black eyedropper with a white edge. Its tip is at the lower left, and the
/// tip is the hot spot.
///
/// # Panics
///
/// Panics if `side` is 0.
#[must_use]
pub fn eyedropper_cursor_picture(side: u16) -> CursorPicture {
    let side_px = i32::from(side);
    let info = ImageInfo::new(
        (side_px, side_px),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let mut surface = surfaces::raster(&info, None, None).expect("a small raster surface is made");
    let unit = f32::from(side) / DRAWN_SIDE;
    let canvas = surface.canvas();
    canvas.clear(SkColor::TRANSPARENT);
    canvas.scale((unit, unit));
    canvas.translate(TIP);
    canvas.rotate(-45., None);
    draw_eyedropper(canvas);
    let row_bytes = usize::from(side) * 4;
    let mut pixels = vec![0; row_bytes * usize::from(side)];
    assert!(surface.read_pixels(&info, &mut pixels, row_bytes, (0, 0)));
    CursorPicture {
        pixels,
        hot_spot: (
            (TIP.0 * unit).floor() as u16,
            (TIP.1 * unit).ceil() as u16 - 1,
        ),
    }
}

fn draw_eyedropper(canvas: &Canvas) {
    let tube = SkPath::polygon(
        &[(0., 0.), (4., -2.75), (18., -2.75), (18., 2.75), (4., 2.75)].map(Point::from),
        true,
        None,
        None,
    );
    let inside = SkPath::polygon(
        &[(3.5, 0.), (5., -1.1), (17., -1.1), (17., 1.1), (5., 1.1)].map(Point::from),
        true,
        None,
        None,
    );
    let collar = RRect::new_rect_xy(SkRect::new(17., -6., 20.5, 6.), 1.5, 1.5);
    let bulb = RRect::new_rect_xy(SkRect::new(19., -3.75, 31., 3.75), 3.75, 3.75);
    for paint in [edge(), fill(SkColor::BLACK)] {
        canvas.draw_path(&tube, &paint);
        canvas.draw_rrect(collar, &paint);
        canvas.draw_rrect(bulb, &paint);
    }
    canvas.draw_path(&inside, &fill(SkColor::WHITE));
}

fn fill(color: SkColor) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true).set_color(color);
    paint
}

fn edge() -> Paint {
    let mut paint = fill(SkColor::WHITE);
    paint
        .set_style(PaintStyle::StrokeAndFill)
        .set_stroke_width(EDGE_WIDTH)
        .set_stroke_join(PaintJoin::Round);
    paint
}
