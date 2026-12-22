use skia_safe::{
    AlphaType, Canvas, Color, ColorType, ImageInfo, Paint, PaintCap, PaintJoin, PaintStyle, Path,
    Point, Rect, surfaces,
};

const DRAWN_SIDE: f32 = 32.;
const CENTER: (f32, f32) = (16., 21.);
const RADIUS: f32 = 10.;
const START_DEGREES: f32 = 205.;
const SWEEP_DEGREES: f32 = 130.;
const EDGE: Stroke = Stroke {
    color: Color::WHITE,
    line_width: 7.,
    head_grow: 2.,
};
const BODY: Stroke = Stroke {
    color: Color::BLACK,
    line_width: 2.5,
    head_grow: 0.25,
};

struct Stroke {
    color: Color,
    line_width: f32,
    head_grow: f32,
}

/// Returns the pixels of the cursor shown over the rotate handle, `side` pixels square.
///
/// The cursor is a curved double arrow around the middle, black with a white edge. The
/// pixels are RGBA, row by row from the top, with alpha that is not premultiplied.
///
/// # Panics
///
/// Panics if `side` is 0.
#[must_use]
pub fn rotate_cursor_pixels(side: u16) -> Vec<u8> {
    let side_px = i32::from(side);
    let info = ImageInfo::new(
        (side_px, side_px),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let mut surface = surfaces::raster(&info, None, None).expect("a small raster surface is made");
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    let unit = f32::from(side) / DRAWN_SIDE;
    canvas.scale((unit, unit));
    draw_arrow(canvas, &EDGE);
    draw_arrow(canvas, &BODY);
    let row_bytes = usize::from(side) * 4;
    let mut pixels = vec![0; row_bytes * usize::from(side)];
    assert!(surface.read_pixels(&info, &mut pixels, row_bytes, (0, 0)));
    pixels
}

fn draw_arrow(canvas: &Canvas, stroke: &Stroke) {
    let mut line = Paint::default();
    line.set_anti_alias(true)
        .set_color(stroke.color)
        .set_style(PaintStyle::Stroke)
        .set_stroke_width(stroke.line_width)
        .set_stroke_cap(PaintCap::Butt);
    let arc = Rect::from_xywh(
        CENTER.0 - RADIUS,
        CENTER.1 - RADIUS,
        RADIUS * 2.,
        RADIUS * 2.,
    );
    canvas.draw_arc(arc, START_DEGREES, SWEEP_DEGREES, false, &line);
    let mut head = Paint::default();
    head.set_anti_alias(true)
        .set_color(stroke.color)
        .set_style(PaintStyle::StrokeAndFill)
        .set_stroke_width(stroke.head_grow * 2.)
        .set_stroke_join(PaintJoin::Round);
    for points in [
        arrow_head(START_DEGREES, false),
        arrow_head(START_DEGREES + SWEEP_DEGREES, true),
    ] {
        canvas.draw_path(&Path::polygon(&points, true, None, None), &head);
    }
}

fn arrow_head(degrees: f32, is_clockwise: bool) -> [Point; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = Point::new(CENTER.0 + RADIUS * cos, CENTER.1 + RADIUS * sin);
    let along = if is_clockwise {
        Point::new(-sin, cos)
    } else {
        Point::new(sin, -cos)
    };
    let out = Point::new(cos, sin);
    [
        at + out * 5. - along,
        at - out * 5. - along,
        at + along * 6.,
    ]
}
