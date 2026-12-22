use skia_safe::{
    AlphaType, Color, ColorType, ImageInfo, Paint, PaintCap, PaintStyle, Path, Point, Rect,
    surfaces,
};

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
    let unit = f32::from(side) / 32.;
    canvas.scale((unit, unit));
    let arc = Rect::from_xywh(
        CENTER.0 - RADIUS,
        CENTER.1 - RADIUS,
        RADIUS * 2.,
        RADIUS * 2.,
    );
    let (start, sweep) = (205., 130.);
    let arrow_heads = [arrow_head(start, -1.), arrow_head(start + sweep, 1.)];
    for (color, width, grow) in [(Color::WHITE, 6., 1.5), (Color::BLACK, 2.5, 0.)] {
        let mut line = Paint::default();
        line.set_anti_alias(true)
            .set_color(color)
            .set_style(PaintStyle::Stroke)
            .set_stroke_width(width)
            .set_stroke_cap(PaintCap::Butt);
        canvas.draw_arc(arc, start, sweep, false, &line);
        let mut head = Paint::default();
        head.set_anti_alias(true).set_color(color);
        if grow > 0. {
            head.set_style(PaintStyle::StrokeAndFill)
                .set_stroke_width(grow * 2.)
                .set_stroke_join(skia_safe::PaintJoin::Round);
        }
        for points in &arrow_heads {
            canvas.draw_path(&Path::polygon(points, true, None, None), &head);
        }
    }
    let mut pixels = vec![0; usize::from(side) * usize::from(side) * 4];
    let row_bytes = usize::from(side) * 4;
    assert!(surface.read_pixels(&info, &mut pixels, row_bytes, (0, 0)));
    pixels
}

const CENTER: (f32, f32) = (16., 21.);
const RADIUS: f32 = 10.;

fn arrow_head(degrees: f32, turn: f32) -> [Point; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = Point::new(CENTER.0 + RADIUS * cos, CENTER.1 + RADIUS * sin);
    let along = Point::new(-sin * turn, cos * turn);
    let out = Point::new(cos, sin);
    [
        at + out * 5. - along * 1.,
        at - out * 5. - along * 1.,
        at + along * 6.,
    ]
}
