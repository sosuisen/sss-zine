use std::{io::Cursor, path::PathBuf};

use image::{ImageFormat, RgbImage};
use tempfile::TempDir;

use super::object_opacity::{BACK, Color, Kind, near, opened, rendered, zine};
use super::saving::FakeDialog;
use super::sheet_view::sheet_area;

const LEFT: Color = [230, 40, 40];
const RIGHT: Color = [40, 40, 230];
// The frame is 200x40 with its center at (300, 170). Turned by 90 degrees, it covers x 280..320
// and y 70..270, and its left half comes to the top.
const FRAME: (i32, i32, u32, u32) = (200, 150, 200, 40);
const TURNED_TOP: (f32, f32) = (300., 100.);
const TURNED_BOTTOM: (f32, f32) = (300., 240.);
const FRAME_LEFT: (f32, f32) = (220., 170.);
const FRAME_RIGHT: (f32, f32) = (380., 170.);

fn hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

fn two_color_png() -> Vec<u8> {
    let picture = image::RgbaImage::from_fn(20, 10, |x, _| {
        let color = if x < 10 { LEFT } else { RIGHT };
        image::Rgba([color[0], color[1], color[2], 255])
    });
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn two_color_svg() -> Vec<u8> {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10" viewBox="0 0 20 10"><rect width="10" height="10" fill="{}"/><rect x="10" width="10" height="10" fill="{}"/></svg>"##,
        hex(LEFT),
        hex(RIGHT)
    )
    .into_bytes()
}

pub(super) fn two_color_file(
    dir: &TempDir,
    kind: Kind,
    frame: (i32, i32, u32, u32),
    extra: &str,
) -> PathBuf {
    let (x, y, width, height) = frame;
    let place = format!(r#""x": {x}, "y": {y}, "width": {width}, "height": {height}{extra}"#);
    let (object, file) = match kind {
        Kind::Image => (
            format!(
                r#"{{"type": "image", {place}, "file": "images/1.png", "name": "sample.png"}}"#
            ),
            ("images/1.png", two_color_png()),
        ),
        Kind::Drawing => (
            format!(
                r#"{{"type": "drawing", {place}, "plugin": "shapes/sample.wasm", "plugin_version": 1, "arguments": [], "file": "drawings/1.svg"}}"#
            ),
            ("drawings/1.svg", two_color_svg()),
        ),
        Kind::Text => unreachable!("a text has no picture of two colors"),
    };
    zine(dir.path(), "", &[object], &[file])
}

struct Picture {
    pixels: RgbImage,
    origin: (f32, f32),
}

impl Picture {
    fn of_sheet(dir: &TempDir, file: PathBuf) -> Self {
        let mut runner = opened(dir, file, &FakeDialog::default());
        let sheet = sheet_area(&runner);
        Self {
            pixels: rendered(&mut runner),
            origin: (sheet.left, sheet.top),
        }
    }

    fn at(&self, (x, y): (f32, f32)) -> Color {
        self.pixels
            .get_pixel((x + self.origin.0) as u32, (y + self.origin.1) as u32)
            .0
    }

    fn assert_at(&self, point: (f32, f32), expected: Color, case: &str) {
        let actual = self.at(point);
        assert!(
            near(actual, expected),
            "{case} at {point:?}: {actual:?} is not {expected:?}"
        );
    }
}

// 角度が90度の画像と描画オブジェクトは、枠の中心のまわりに時計回りに回って、台紙に描かれる。横長の枠は縦長に描かれ、絵の左の半分が上に来る。回す前の枠の左右の端には、何も描かれない。
#[test]
fn image_and_drawing_turned_by_90_degrees_are_drawn_turned_on_the_sheet() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let file = two_color_file(&dir, kind, FRAME, r#", "rotation": 90"#);

        let picture = Picture::of_sheet(&dir, file);

        let case = format!("{kind:?}");
        picture.assert_at(TURNED_TOP, LEFT, &case);
        picture.assert_at(TURNED_BOTTOM, RIGHT, &case);
        picture.assert_at(FRAME_LEFT, BACK, &case);
        picture.assert_at(FRAME_RIGHT, BACK, &case);
    }
}

// 回す前の枠が台紙の外にあっても、回した絵が台紙に入る所は、描かれる。台紙の上の外にある400px×20pxの横長の枠を90度回すと、絵の右の半分が、台紙の上の端から下へ入る。
#[test]
fn turned_picture_whose_frame_is_outside_the_sheet_is_drawn_where_it_comes_in() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let file = two_color_file(&dir, kind, (100, -40, 400, 20), r#", "rotation": 90"#);

        let picture = Picture::of_sheet(&dir, file);

        let case = format!("{kind:?}");
        picture.assert_at((300., 100.), RIGHT, &case);
        picture.assert_at((300., 200.), BACK, &case);
    }
}
