use std::{io::Cursor, path::PathBuf};

use freya_testing::prelude::*;
use image::{DynamicImage, ImageFormat, RgbImage};
use tempfile::TempDir;

use super::exporting::export;
use super::object_opacity::{BACK, Color, Kind, mix, near, opened, rendered, zine};
use super::saving::FakeDialog;
use super::sheet_settings::{click_label, type_into_the_dialog_width};
use super::sheet_view::{Area, sheet_area};
use super::text::labelled_areas;
use super::waiting::wait_until;

pub(super) const LEFT: Color = [230, 40, 40];
pub(super) const RIGHT: Color = [40, 40, 230];
// The frame is 200x40 with its center at (300, 170). Turned by 90 degrees, it covers x 280..320
// and y 70..270, and its left half comes to the top.
pub(super) const FRAME: (i32, i32, u32, u32) = (200, 150, 200, 40);
pub(super) const TURNED_TOP: (f32, f32) = (300., 100.);
pub(super) const TURNED_BOTTOM: (f32, f32) = (300., 240.);
pub(super) const FRAME_LEFT: (f32, f32) = (220., 170.);
pub(super) const FRAME_RIGHT: (f32, f32) = (380., 170.);
const SHEET: (u32, u32) = (600, 400);
pub(super) const INK: Color = [0, 0, 0];
const SHADOW: Color = [0, 0, 255];
// The text frame is 400x60 with its center at (300, 220). Turned by 90 degrees, it covers x 270..330
// and y 20..420.
const TEXT_FRAME: (i32, i32, u32, u32) = (100, 190, 400, 60);

pub(super) fn hex(color: Color) -> String {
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

pub(super) fn text_file(dir: &TempDir, frame: (i32, i32, u32, u32), extra: &str) -> PathBuf {
    let (x, y, width, height) = frame;
    let object = format!(
        r##"{{"type": "text", "x": {x}, "y": {y}, "width": {width}, "height": {height}, "font_size": 48, "bold": true, "color": "{}", "text": "HHHH"{extra}}}"##,
        hex(INK)
    );
    zine(dir.path(), "", &[object], &[])
}

pub(super) fn lines_file(dir: &TempDir, frame: (i32, i32, u32, u32), extra: &str) -> PathBuf {
    let (x, y, width, height) = frame;
    let object = format!(
        r##"{{"type": "text", "x": {x}, "y": {y}, "width": {width}, "height": {height}, "font_size": 48, "bold": true, "color": "{}", "text": "H\nH\nH"{extra}}}"##,
        hex(INK)
    );
    zine(dir.path(), "", &[object], &[])
}

fn label_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Image => "画像",
        Kind::Drawing => "描画オブジェクト",
        Kind::Text => "テキストのオブジェクト",
    }
}

fn laid_out_box(dir: &TempDir, file: PathBuf, kind: Kind) -> (f32, f32, f32, f32) {
    box_in(
        &opened(dir, file, &FakeDialog::default()),
        kind,
        SHEET.0 as f32,
    )
}

pub(super) fn box_in(runner: &TestingRunner, kind: Kind, sheet_width: f32) -> (f32, f32, f32, f32) {
    let sheet = sheet_area(runner);
    let scale = sheet.width / sheet_width;
    let areas: Vec<Area> = labelled_areas(runner, label_of(kind));
    let area = areas.first().expect("missing the object");
    let left = (area.left - sheet.left) / scale;
    let top = (area.top - sheet.top) / scale;
    (
        left,
        top,
        left + area.width / scale,
        top + area.height / scale,
    )
}

pub(super) fn turned_box(
    frame: (i32, i32, u32, u32),
    height: f32,
    degrees: f32,
) -> (f32, f32, f32, f32) {
    let (x, y, width, frame_height) = (
        frame.0 as f32,
        frame.1 as f32,
        frame.2 as f32,
        frame.3 as f32,
    );
    let center = (x + width / 2., y + frame_height / 2.);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let corners: Vec<(f32, f32)> = [
        (x, y),
        (x + width, y),
        (x, y + height),
        (x + width, y + height),
    ]
    .into_iter()
    .map(|(cx, cy)| (cx - center.0, cy - center.1))
    .map(|(dx, dy)| {
        (
            center.0 + dx * cos - dy * sin,
            center.1 + dx * sin + dy * cos,
        )
    })
    .collect();
    let xs = corners.iter().map(|corner| corner.0);
    let ys = corners.iter().map(|corner| corner.1);
    (
        xs.clone().fold(f32::MAX, f32::min),
        ys.clone().fold(f32::MAX, f32::min),
        xs.fold(f32::MIN, f32::max),
        ys.fold(f32::MIN, f32::max),
    )
}

pub(super) fn assert_box_near(
    actual: (f32, f32, f32, f32),
    expected: (f32, f32, f32, f32),
    case: &str,
) {
    let close = [
        (actual.0, expected.0),
        (actual.1, expected.1),
        (actual.2, expected.2),
        (actual.3, expected.3),
    ]
    .iter()
    .all(|(a, e)| (a - e).abs() < 1.);
    assert!(close, "{case}: {actual:?} is not {expected:?}");
}

pub(super) struct Picture {
    pixels: RgbImage,
    origin: (f32, f32),
    scale: f32,
}

impl Picture {
    pub(super) fn of_sheet(dir: &TempDir, file: PathBuf) -> Self {
        let mut runner = opened(dir, file, &FakeDialog::default());
        let sheet = sheet_area(&runner);
        Self {
            pixels: rendered(&mut runner),
            origin: (sheet.left, sheet.top),
            scale: sheet.width / SHEET.0 as f32,
        }
    }

    pub(super) fn of_png(dir: &TempDir, file: PathBuf) -> Self {
        let dialog = FakeDialog::default();
        dialog.export(Some(dir.path().join("sample.png")));
        let mut runner = opened(dir, file, &dialog);
        Self {
            pixels: DynamicImage::ImageRgba8(export(&mut runner, dir)).to_rgb8(),
            origin: (0., 0.),
            scale: 1.,
        }
    }

    pub(super) fn box_of(&self, color: Color) -> Option<(f32, f32, f32, f32)> {
        let points: Vec<(f32, f32)> = (0..SHEET.1)
            .flat_map(|y| (0..SHEET.0).map(move |x| (x as f32, y as f32)))
            .filter(|point| near(self.at(*point), color))
            .collect();
        let xs = points.iter().map(|point| point.0);
        let ys = points.iter().map(|point| point.1);
        (!points.is_empty()).then(|| {
            (
                xs.clone().fold(f32::MAX, f32::min),
                ys.clone().fold(f32::MAX, f32::min),
                xs.fold(f32::MIN, f32::max),
                ys.fold(f32::MIN, f32::max),
            )
        })
    }

    fn at(&self, (x, y): (f32, f32)) -> Color {
        self.pixels
            .get_pixel(
                (x * self.scale + self.origin.0) as u32,
                (y * self.scale + self.origin.1) as u32,
            )
            .0
    }

    pub(super) fn assert_at(&self, point: (f32, f32), expected: Color, case: &str) {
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

// 角度が45度の画像と描画オブジェクトは、斜めに描かれる。絵の左の半分は左上に、右の半分は右下に来て、回す前の枠の左右の端には、何も描かれない。
#[test]
fn image_and_drawing_turned_by_45_degrees_are_drawn_aslant_on_the_sheet() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let file = two_color_file(&dir, kind, FRAME, r#", "rotation": 45"#);

        let picture = Picture::of_sheet(&dir, file);

        let case = format!("{kind:?}");
        picture.assert_at((258., 128.), LEFT, &case);
        picture.assert_at((342., 212.), RIGHT, &case);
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

// 角度が90度のテキストは、枠の中心のまわりに回って描かれる。横に並んだ文字は、縦に並んで描かれ、回した枠の中に収まる。
#[test]
fn text_turned_by_90_degrees_is_drawn_vertically_in_its_turned_frame() {
    let dir = TempDir::new().unwrap();
    let file = text_file(&dir, TEXT_FRAME, r#", "rotation": 90"#);

    let picture = Picture::of_sheet(&dir, file);

    let (left, top, right, bottom) = picture.box_of(INK).expect("no ink is drawn");
    assert!(
        bottom - top > (right - left) * 2.,
        "{left}, {top}, {right}, {bottom}"
    );
    assert!(left >= 270. && right < 330., "{left}, {right}");
}

// テキストの影は、テキストと一緒に回る。下へずれる影は、90度回したテキストでは、左へずれて描かれる。
#[test]
fn shadow_turns_with_its_text() {
    let dir = TempDir::new().unwrap();
    let file = text_file(
        &dir,
        TEXT_FRAME,
        r##", "shadow": true, "shadow_x": 0, "shadow_y": 100, "shadow_blur": 0, "shadow_color": "#0000ff", "rotation": 90"##,
    );

    let picture = Picture::of_sheet(&dir, file);

    let ink = picture.box_of(INK).expect("no ink is drawn");
    let shadow = picture.box_of(SHADOW).expect("no shadow is drawn");
    assert!(shadow.0 < ink.0 - 30., "shadow {shadow:?}, ink {ink:?}");
    assert!(
        (shadow.1 - ink.1).abs() < 10.,
        "shadow {shadow:?}, ink {ink:?}"
    );
}

// 不透明度は、回したオブジェクトにも効く。不透明度が50%で90度回した画像は、回した形のまま、下の色と半分ずつ混ざる。
#[test]
fn half_opaque_turned_picture_is_mixed_where_it_is_turned() {
    let dir = TempDir::new().unwrap();
    let file = two_color_file(
        &dir,
        Kind::Image,
        FRAME,
        r#", "rotation": 90, "opacity": 50"#,
    );

    let picture = Picture::of_sheet(&dir, file);

    picture.assert_at(TURNED_TOP, mix(LEFT, BACK, 0.5), "turned top");
    picture.assert_at(FRAME_LEFT, BACK, "frame left");
}

// 書き出したPNGでも、角度のある画像と描画オブジェクトは、回して描かれる。回す前の枠が台紙の外にあっても、回した絵が台紙に入る所は描かれる。
#[test]
fn turned_picture_is_drawn_turned_in_the_exported_png() {
    for kind in [Kind::Image, Kind::Drawing] {
        let case = format!("{kind:?}");
        let dir = TempDir::new().unwrap();
        let file = two_color_file(&dir, kind, FRAME, r#", "rotation": 90"#);
        let picture = Picture::of_png(&dir, file);
        picture.assert_at(TURNED_TOP, LEFT, &case);
        picture.assert_at(TURNED_BOTTOM, RIGHT, &case);
        picture.assert_at(FRAME_LEFT, BACK, &case);

        let dir = TempDir::new().unwrap();
        let file = two_color_file(&dir, kind, (100, -40, 400, 20), r#", "rotation": 90"#);
        let picture = Picture::of_png(&dir, file);
        picture.assert_at((300., 100.), RIGHT, &case);
    }
}

// 書き出したPNGでも、角度のあるテキストは、影と一緒に回して描かれる。
#[test]
fn turned_text_and_its_shadow_are_drawn_turned_in_the_exported_png() {
    let dir = TempDir::new().unwrap();
    let file = text_file(
        &dir,
        TEXT_FRAME,
        r##", "shadow": true, "shadow_x": 0, "shadow_y": 100, "shadow_blur": 0, "shadow_color": "#0000ff", "rotation": 90"##,
    );

    let picture = Picture::of_png(&dir, file);

    let ink = picture.box_of(INK).expect("no ink is drawn");
    let shadow = picture.box_of(SHADOW).expect("no shadow is drawn");
    assert!(ink.3 - ink.1 > (ink.2 - ink.0) * 2., "ink {ink:?}");
    assert!(shadow.0 < ink.0 - 30., "shadow {shadow:?}, ink {ink:?}");
}

// 回す前の枠が台紙の外にあるテキストも、回した文字が台紙に入る所は、描かれる。台紙の上の外にある横長の枠を-90度（反時計回りに90度）回すと、文字が台紙の上の端から下へ入る。
#[test]
fn turned_text_whose_frame_is_outside_the_sheet_is_drawn_where_it_comes_in() {
    let dir = TempDir::new().unwrap();
    let file = text_file(&dir, (100, -130, 400, 60), r#", "rotation": -90"#);

    let picture = Picture::of_sheet(&dir, file);

    let (left, top, right, bottom) = picture.box_of(INK).expect("no ink is drawn");
    assert!(
        top < 10. && bottom > 60.,
        "{left}, {top}, {right}, {bottom}"
    );
    assert!(
        left >= 270. && right < 330.,
        "{left}, {top}, {right}, {bottom}"
    );
}

// 枠からはみ出したテキストの行も、回したテキストと一緒に描かれる。台紙の下の外にある枠の、はみ出した行は、180度回すと台紙に入る。
#[test]
fn overflowing_lines_of_a_turned_text_are_drawn_where_they_come_in() {
    let dir = TempDir::new().unwrap();
    let file = lines_file(&dir, (100, 410, 400, 20), r#", "rotation": 180"#);

    let picture = Picture::of_sheet(&dir, file);

    let (left, top, right, bottom) = picture.box_of(INK).expect("no ink is drawn");
    assert!(
        top < 330. && bottom > 390.,
        "{left}, {top}, {right}, {bottom}"
    );
}

// 回した画像と描画オブジェクトの配置の範囲は、回した枠をちょうど囲む四角である。
#[test]
fn turned_picture_is_laid_out_over_the_box_around_its_turned_frame() {
    for kind in [Kind::Image, Kind::Drawing] {
        for degrees in [30, -150] {
            let dir = TempDir::new().unwrap();
            let file = two_color_file(&dir, kind, FRAME, &format!(r#", "rotation": {degrees}"#));

            let laid_out = laid_out_box(&dir, file, kind);

            let expected = turned_box(FRAME, FRAME.3 as f32, degrees as f32);
            assert_box_near(laid_out, expected, &format!("{kind:?} {degrees}"));
        }
    }
}

// 回したテキストの配置の範囲は、回した枠と、枠からはみ出した行を、ちょうど囲む四角である。はみ出した行の高さは、回さないときのテキストの高さである。
#[test]
fn turned_text_is_laid_out_over_the_box_around_its_turned_frame_and_overflow() {
    let dir = TempDir::new().unwrap();
    let file = lines_file(&dir, TEXT_FRAME, "");
    let (_, top, _, bottom) = laid_out_box(&dir, file, Kind::Text);
    let height = bottom - top;
    assert!(height > TEXT_FRAME.3 as f32 * 2., "{height}");

    for degrees in [90, -90, 180, 30] {
        let dir = TempDir::new().unwrap();
        let file = lines_file(&dir, TEXT_FRAME, &format!(r#", "rotation": {degrees}"#));

        let laid_out = laid_out_box(&dir, file, Kind::Text);

        let expected = turned_box(TEXT_FRAME, height, degrees as f32);
        assert_box_near(laid_out, expected, &format!("{degrees}"));
    }
}

// 台紙のサイズを変えても、回したオブジェクトの配置の範囲は、台紙の上の同じ所にある。
#[test]
fn turned_picture_stays_in_place_when_the_sheet_is_resized() {
    let dir = TempDir::new().unwrap();
    let file = two_color_file(&dir, Kind::Image, FRAME, r#", "rotation": 90"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());

    click_label(&mut runner, "設定");
    type_into_the_dialog_width(&mut runner, "0");
    runner.press_key(Key::Named(NamedKey::Enter));
    wait_until(&mut runner, "the sheet resized", |runner| {
        let sheet = sheet_area(runner);
        sheet.width > sheet.height * 10.
    });

    let expected = turned_box(FRAME, FRAME.3 as f32, 90.);
    assert_box_near(
        box_in(&runner, Kind::Image, 6000.),
        expected,
        "after resizing",
    );
}
