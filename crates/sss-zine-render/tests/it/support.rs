use std::{io::Cursor, path::PathBuf};

use image::{ImageFormat, Rgba, RgbaImage};
use skia_safe::{Color, Surface, surfaces};
use sss_zine_document::{
    DecodedImage, DrawingObject, Frame, ImageObject, LetterSpacing, Object, ObjectId, RgbColor,
    Sheet, SheetSize, TextAlign, TextObject, WritingMode,
};
use sss_zine_render::{Caret, Resources, draw_object, draw_sheet};

pub(super) type Edges = (f32, f32, f32, f32);
pub(super) type Ends = (usize, usize);
pub(super) type Span = (f32, f32);

pub(super) const WHITE: [u8; 3] = [255, 255, 255];
pub(super) const RED: [u8; 3] = [255, 0, 0];
pub(super) const BLUE: [u8; 3] = [0, 0, 255];
pub(super) const GREEN: [u8; 3] = [0, 128, 0];

pub(super) struct Picture(Surface);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ink {
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) right: i32,
    pub(super) bottom: i32,
}

impl Ink {
    pub(super) fn width(self) -> i32 {
        self.right - self.left
    }

    pub(super) fn height(self) -> i32 {
        self.bottom - self.top
    }
}

impl Picture {
    pub(super) fn new(width: i32, height: i32) -> Self {
        let mut surface = surfaces::raster_n32_premul((width, height)).unwrap();
        surface.canvas().clear(Color::WHITE);
        Self(surface)
    }

    pub(super) fn of_sheet(sheet: &Sheet, scale: f32) -> Self {
        let size = sheet.size();
        let mut picture = Self::new(
            (size.width() as f32 * scale).round() as i32,
            (size.height() as f32 * scale).round() as i32,
        );
        picture.draw_sheet(sheet, scale, &Resources::with_system_fonts());
        picture
    }

    pub(super) fn of_object(object: &Object, scale: f32) -> Self {
        let mut picture = Self::new(200, 200);
        picture.draw_object(object, scale, &Resources::with_system_fonts());
        picture
    }

    pub(super) fn draw_sheet(&mut self, sheet: &Sheet, scale: f32, resources: &Resources) {
        draw_sheet(self.0.canvas(), sheet, scale, resources);
    }

    pub(super) fn draw_object(&mut self, object: &Object, scale: f32, resources: &Resources) {
        draw_object(self.0.canvas(), object, scale, resources);
    }

    pub(super) fn canvas(&mut self) -> &skia_safe::Canvas {
        self.0.canvas()
    }

    pub(super) fn color_at(&mut self, x: i32, y: i32) -> [u8; 3] {
        let pixels = self.0.peek_pixels().unwrap();
        let color = pixels.get_color((x, y));
        [color.r(), color.g(), color.b()]
    }

    pub(super) fn ink(&mut self, is_ink: impl Fn([u8; 3]) -> bool) -> Option<Ink> {
        let (width, height) = (self.0.width(), self.0.height());
        let mut found: Option<Ink> = None;
        for y in 0..height {
            for x in 0..width {
                if !is_ink(self.color_at(x, y)) {
                    continue;
                }
                let ink = found.get_or_insert(Ink {
                    left: x,
                    top: y,
                    right: x + 1,
                    bottom: y + 1,
                });
                ink.left = ink.left.min(x);
                ink.right = ink.right.max(x + 1);
                ink.bottom = ink.bottom.max(y + 1);
            }
        }
        found
    }

    pub(super) fn dark_ink(&mut self) -> Option<Ink> {
        self.ink(is_dark)
    }
}

pub(super) fn is_dark(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel < 128)
}

pub(super) fn is_near(actual: [u8; 3], expected: [u8; 3]) -> bool {
    actual
        .iter()
        .zip(expected)
        .all(|(actual, expected)| actual.abs_diff(expected) <= 3)
}

pub(super) fn assert_color(picture: &mut Picture, (x, y): (i32, i32), expected: [u8; 3]) {
    let actual = picture.color_at(x, y);
    assert!(
        is_near(actual, expected),
        "at ({x}, {y}): {actual:?}, expected {expected:?}"
    );
}

pub(super) fn decoded(picture: &RgbaImage) -> DecodedImage {
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    DecodedImage::decode(bytes.get_ref()).unwrap()
}

pub(super) fn plain(width: u32, height: u32, color: [u8; 3]) -> RgbaImage {
    let [red, green, blue] = color;
    RgbaImage::from_pixel(width, height, Rgba([red, green, blue, 255]))
}

pub(super) fn halves(left: [u8; 3], right: [u8; 3]) -> RgbaImage {
    RgbaImage::from_fn(40, 40, |x, _| {
        let [red, green, blue] = if x < 20 { left } else { right };
        Rgba([red, green, blue, 255])
    })
}

pub(super) fn image_object(id: u64, frame: Frame, picture: &RgbaImage) -> Object {
    Object::Image(ImageObject::new(
        ObjectId::new(id),
        PathBuf::from("sample.png"),
        frame,
        decoded(picture),
    ))
}

pub(super) fn plain_image(id: u64, frame: Frame, color: [u8; 3]) -> Object {
    image_object(id, frame, &plain(10, 10, color))
}

pub(super) fn drawing_object(id: u64, frame: Frame, svg: &str) -> Object {
    Object::Drawing(DrawingObject::new(
        ObjectId::new(id),
        "sample/shape.wasm".to_owned(),
        1,
        Vec::new(),
        svg.to_owned(),
        frame,
    ))
}

pub(super) fn text_object(
    id: u64,
    frame: Frame,
    font_size: u32,
    mode: WritingMode,
    text: &str,
) -> TextObject {
    let mut object = TextObject::new(
        ObjectId::new(id),
        frame,
        std::num::NonZeroU32::new(font_size).expect("font size is not 0"),
        mode,
    );
    object.set_text(text.to_owned());
    object
}

pub(super) fn sheet_of(width: u32, height: u32, objects: Vec<Object>) -> Sheet {
    Sheet::new(
        SheetSize::new(width, height).unwrap(),
        objects,
        RgbColor::WHITE,
        None,
    )
}

pub(super) fn test_font_resources() -> Resources {
    Resources::with_only_font(include_bytes!("../fonts/SSSZineTest-Regular.ttf"))
}

pub(super) fn text_in(width: i64, text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, width, 100),
        20,
        WritingMode::HorizontalTb,
        text,
    )
}

pub(super) fn column_in(height: i64, text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, 200, height),
        20,
        WritingMode::VerticalRl,
        text,
    )
}

pub(super) fn formatted(mut text: TextObject, align: TextAlign, spacing: i32) -> TextObject {
    let mut format = text.format();
    format.align = align;
    format.letter_spacing = LetterSpacing::new(spacing).unwrap();
    text.set_format(format);
    text
}

pub(super) fn aligned(text: TextObject, align: TextAlign) -> TextObject {
    formatted(text, align, 0)
}

pub(super) fn boxes_of(object: &TextObject) -> Vec<Edges> {
    let end = object.text().encode_utf16().count();
    test_font_resources()
        .text_layout(object, 1.)
        .geometry()
        .cell_boxes((0, end))
}

pub(super) fn lines_of(object: &TextObject) -> Vec<Ends> {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.geometry();
    (0..geometry.line_count())
        .map(|line| geometry.line_ends(line))
        .collect()
}

pub(super) fn lines_and_spans(object: &TextObject) -> (Vec<Ends>, Vec<Span>) {
    let is_vertical = object.writing_mode() == WritingMode::VerticalRl;
    let spans = boxes_of(object)
        .iter()
        .map(|edges| {
            if is_vertical {
                (edges.1, edges.3)
            } else {
                (edges.0, edges.2)
            }
        })
        .collect();
    (lines_of(object), spans)
}

pub(super) fn carets_at(object: &TextObject, points: &[(f32, f32)]) -> Vec<Caret> {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    points
        .iter()
        .map(|point| layout.geometry().index_at(*point))
        .collect()
}

fn is_close(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 0.01
}

pub(super) fn assert_spans(actual: &[Span], expected: &[Span]) {
    let is_same = actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| is_close(a.0, b.0) && is_close(a.1, b.1));
    assert!(is_same, "{actual:?}, expected {expected:?}");
}

pub(super) fn assert_edges(actual: &[Edges], expected: &[Edges]) {
    let is_same = actual.len() == expected.len()
        && actual.iter().zip(expected).all(|(a, b)| {
            is_close(a.0, b.0) && is_close(a.1, b.1) && is_close(a.2, b.2) && is_close(a.3, b.3)
        });
    assert!(is_same, "{actual:?}, expected {expected:?}");
}
