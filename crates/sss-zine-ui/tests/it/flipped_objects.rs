use accesskit::Toggled;
use std::{io::Cursor, path::PathBuf};

use freya::prelude::*;
use freya_testing::prelude::*;
use image::ImageFormat;
use tempfile::TempDir;

use super::format_dialog::choice;
use super::format_spacing::input;
use super::language::has_label;
use super::language::{in_each_language, tr};
use super::object_opacity::{Color, Kind, near, opened, rendered, zine};
use super::opening::press_open;
use super::rotated_objects::{FRAME, INK, LEFT, Picture, RIGHT, hex, text_file, two_color_file};
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::show_sheet_with_dialogs;
use super::sheet_view::{Area, area_of, sheet_area, toolbar_area};
use super::size_fields::{ROW_HEIGHT, height_name, is_inside, toolbar_label, width_name};
use super::text::click;
use super::waiting::{settle, shown_label_area, wait_until};
use super::zooming::press_with_shortcut_key;

const TOP_LEFT: Color = [230, 40, 40];
const TOP_RIGHT: Color = [40, 40, 230];
const BOTTOM_LEFT: Color = [40, 200, 40];
const BOTTOM_RIGHT: Color = [230, 200, 40];
// The frame is 200x40 at (60, 80), so its center (160, 100) is off the center of the 600x400
// sheet. These points are 10px and 5px inside the corners, in its four quarters.
const OFF_FRAME: (i32, i32, u32, u32) = (60, 80, 200, 40);
const QUARTERS: [(f32, f32); 4] = [(70., 85.), (250., 85.), (70., 115.), (250., 115.)];
// Turned by 90 degrees, OFF_FRAME covers x 140..180 and y 0..200. Its left half comes to the top.
const OFF_TURNED_TOP: (f32, f32) = (160., 30.);
const OFF_TURNED_BOTTOM: (f32, f32) = (160., 170.);
// The text frame is 300x160 with its center at (190, 140).
const TEXT_FRAME: (i32, i32, u32, u32) = (40, 60, 300, 160);
const TEXT_CENTER: (f32, f32) = (190., 140.);
const DISPLAY_SCALE: f32 = 1.5;

fn flip_horizontally_name() -> &'static str {
    tr("左右反転", "Flip horizontally")
}

fn flip_vertically_name() -> &'static str {
    tr("上下反転", "Flip vertically")
}

struct Toggle {
    area: Area,
    is_on: bool,
    is_disabled: bool,
}

fn toggle(runner: &TestingRunner, name: &str) -> Toggle {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(name)
                && accessibility.builder.toggled().is_some())
            .then(|| Toggle {
                area: area_of(&node),
                is_on: accessibility.builder.toggled() == Some(Toggled::True),
                is_disabled: accessibility.builder.is_disabled(),
            })
        })
        .unwrap_or_else(|| panic!("missing the toggle: {name}"))
}

fn press_toggle(runner: &mut TestingRunner, name: &str) {
    let at = toggle(runner, name).area.center();
    click(runner, at);
    settle(runner);
}

fn quarter_png() -> Vec<u8> {
    let picture = image::RgbaImage::from_fn(20, 10, |x, y| {
        let color = match (x < 10, y < 5) {
            (true, true) => TOP_LEFT,
            (false, true) => TOP_RIGHT,
            (true, false) => BOTTOM_LEFT,
            (false, false) => BOTTOM_RIGHT,
        };
        image::Rgba([color[0], color[1], color[2], 255])
    });
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn quarter_svg() -> Vec<u8> {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10" viewBox="0 0 20 10"><rect width="10" height="5" fill="{}"/><rect x="10" width="10" height="5" fill="{}"/><rect y="5" width="10" height="5" fill="{}"/><rect x="10" y="5" width="10" height="5" fill="{}"/></svg>"##,
        hex(TOP_LEFT),
        hex(TOP_RIGHT),
        hex(BOTTOM_LEFT),
        hex(BOTTOM_RIGHT)
    )
    .into_bytes()
}

fn quarter_file(dir: &TempDir, kind: Kind, extra: &str) -> PathBuf {
    let (x, y, width, height) = OFF_FRAME;
    let place = format!(r#""x": {x}, "y": {y}, "width": {width}, "height": {height}{extra}"#);
    let (object, file) = match kind {
        Kind::Image => (
            format!(
                r#"{{"type": "image", {place}, "file": "images/1.png", "name": "sample.png"}}"#
            ),
            ("images/1.png", quarter_png()),
        ),
        Kind::Drawing => (
            format!(
                r#"{{"type": "drawing", {place}, "plugin": "shapes/sample.wasm", "plugin_version": 1, "arguments": [], "file": "drawings/1.svg"}}"#
            ),
            ("drawings/1.svg", quarter_svg()),
        ),
        Kind::Text => unreachable!("a text has no picture of four colors"),
    };
    zine(dir.path(), "", &[object], &[file])
}

fn quarter_colors(runner: &mut TestingRunner) -> Vec<Color> {
    let sheet = sheet_area(runner);
    let scale = sheet.width / 600.;
    let picture = rendered(runner);
    QUARTERS
        .iter()
        .map(|(x, y)| {
            picture
                .get_pixel(
                    (x * scale + sheet.left) as u32,
                    (y * scale + sheet.top) as u32,
                )
                .0
        })
        .collect()
}

fn png_quarter_colors(picture: &Picture) -> Vec<Color> {
    QUARTERS.iter().map(|point| picture.at(*point)).collect()
}

fn mirrored(plain: (f32, f32, f32, f32), horizontal: bool, vertical: bool) -> (f32, f32, f32, f32) {
    let (left, top, right, bottom) = plain;
    let (left, right) = if horizontal {
        (2. * TEXT_CENTER.0 - right, 2. * TEXT_CENTER.0 - left)
    } else {
        (left, right)
    };
    let (top, bottom) = if vertical {
        (2. * TEXT_CENTER.1 - bottom, 2. * TEXT_CENTER.1 - top)
    } else {
        (top, bottom)
    };
    (left, top, right, bottom)
}

fn assert_box_close(actual: (f32, f32, f32, f32), expected: (f32, f32, f32, f32), case: &str) {
    let close = [
        (actual.0, expected.0),
        (actual.1, expected.1),
        (actual.2, expected.2),
        (actual.3, expected.3),
    ]
    .iter()
    .all(|(a, e)| (a - e).abs() < 3.);
    assert!(close, "{case}: {actual:?} is not {expected:?}");
}

fn press_flip_and_check(runner: &mut TestingRunner, case: &str) {
    click_item(runner, 0);
    press_toggle(runner, flip_horizontally_name());
    let mirrored = [TOP_RIGHT, TOP_LEFT, BOTTOM_RIGHT, BOTTOM_LEFT];
    assert_colors(&quarter_colors(runner), mirrored, case);
    press_toggle(runner, flip_vertically_name());
    let both = [BOTTOM_RIGHT, BOTTOM_LEFT, TOP_RIGHT, TOP_LEFT];
    assert_colors(&quarter_colors(runner), both, case);
}

fn assert_colors(actual: &[Color], expected: [Color; 4], case: &str) {
    let close = actual
        .iter()
        .zip(expected)
        .all(|(actual, expected)| near(*actual, expected));
    assert!(close, "{case}: {actual:?} is not {expected:?}");
}

fn ink_box(picture: &Picture) -> (f32, f32, f32, f32) {
    picture.box_of(INK).expect("missing the ink of the text")
}

// ツールバーの大きさの欄の右の端に、反転のトグルが2段で並ぶ。上の段の「左右反転」は「°」より右に、下の段の「上下反転」は「縦横比固定」より右にある。2つの左の端はそろい、ツールバーに収まる。日本語と英語で確かめる。
#[test]
fn flip_toggles_sit_at_the_right_end_of_the_size_block_in_two_rows() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let file = quarter_file(&dir, Kind::Image, "");
        let mut runner = opened(&dir, file, &FakeDialog::default());
        click_item(&mut runner, 0);

        let toolbar = toolbar_area(&runner);
        let horizontal = toggle(&runner, flip_horizontally_name()).area;
        let vertical = toggle(&runner, flip_vertically_name()).area;
        let degree = toolbar_label(&runner, "°");
        let keep_ratio = choice(&runner, tr("縦横比固定", "Keep ratio"))
            .expect("missing the keep ratio check box")
            .area;
        let width = input(&runner, width_name()).area;
        let height = input(&runner, height_name()).area;

        assert!(
            degree.right() <= horizontal.left,
            "{degree:?} {horizontal:?}"
        );
        assert!(
            keep_ratio.right() <= vertical.left,
            "{keep_ratio:?} {vertical:?}"
        );
        assert_eq!(
            horizontal.left, vertical.left,
            "{horizontal:?} {vertical:?}"
        );
        assert!(
            horizontal.bottom() <= vertical.top + 1.,
            "{horizontal:?} {vertical:?}"
        );
        let (_, middle) = horizontal.center();
        assert!(
            width.top <= middle && middle <= width.bottom(),
            "{width:?} {horizontal:?}"
        );
        let (_, middle) = vertical.center();
        assert!(
            height.top <= middle && middle <= height.bottom(),
            "{height:?} {vertical:?}"
        );
        for area in [horizontal, vertical] {
            assert!(is_inside(toolbar, area), "{toolbar:?} {area:?}");
            assert!(area.height <= ROW_HEIGHT, "{area:?}");
        }
    });
}

// 何も選択していないとき、反転のトグルは押せない。選択すると押せるようになり、そのオブジェクトの反転の状態を表示する。
#[test]
fn flip_toggles_are_disabled_without_a_selection_and_show_the_flip_of_the_selected_object() {
    let dir = TempDir::new().unwrap();
    let file = two_color_file(&dir, Kind::Image, FRAME, r#", "flip_horizontal": true"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    for name in [flip_horizontally_name(), flip_vertically_name()] {
        assert!(toggle(&runner, name).is_disabled, "{name}");
    }

    click_item(&mut runner, 0);

    let horizontal = toggle(&runner, flip_horizontally_name());
    let vertical = toggle(&runner, flip_vertically_name());
    assert!(!horizontal.is_disabled && !vertical.is_disabled);
    assert!(horizontal.is_on);
    assert!(!vertical.is_on);
}

// 「左右反転」を押すと、選択している画像と描画オブジェクトは、枠の中で左右が入れ替わって描かれる。「上下反転」を押すと、上下も入れ替わる。もう一度押すと、元に戻る。
#[test]
fn pressing_the_flip_toggles_mirrors_the_picture_on_the_sheet() {
    for kind in [Kind::Image, Kind::Drawing] {
        let case = format!("{kind:?}");
        let dir = TempDir::new().unwrap();
        let file = quarter_file(&dir, kind, "");
        let mut runner = opened(&dir, file, &FakeDialog::default());
        click_item(&mut runner, 0);
        let plain = [TOP_LEFT, TOP_RIGHT, BOTTOM_LEFT, BOTTOM_RIGHT];
        assert_colors(&quarter_colors(&mut runner), plain, &case);

        press_toggle(&mut runner, flip_horizontally_name());
        assert!(toggle(&runner, flip_horizontally_name()).is_on, "{case}");
        let mirrored = [TOP_RIGHT, TOP_LEFT, BOTTOM_RIGHT, BOTTOM_LEFT];
        assert_colors(&quarter_colors(&mut runner), mirrored, &case);

        press_toggle(&mut runner, flip_vertically_name());
        assert!(toggle(&runner, flip_vertically_name()).is_on, "{case}");
        let both = [BOTTOM_RIGHT, BOTTOM_LEFT, TOP_RIGHT, TOP_LEFT];
        assert_colors(&quarter_colors(&mut runner), both, &case);

        press_toggle(&mut runner, flip_horizontally_name());
        press_toggle(&mut runner, flip_vertically_name());
        assert!(!toggle(&runner, flip_horizontally_name()).is_on, "{case}");
        assert!(!toggle(&runner, flip_vertically_name()).is_on, "{case}");
        assert_colors(&quarter_colors(&mut runner), plain, &case);
    }
}

// 反転したテキストは、枠の中心で鏡に映したように描かれる。枠の中心は台紙の中心から外れている。文字の範囲は、左右反転で左右が、上下反転で上下が、枠の中心について入れ替わる。
#[test]
fn flipped_text_is_drawn_mirrored_in_its_frame() {
    let ink_of = |extra: &str| {
        let dir = TempDir::new().unwrap();
        ink_box(&Picture::of_sheet(&dir, text_file(&dir, TEXT_FRAME, extra)))
    };
    let plain = ink_of("");
    let horizontal = ink_of(r#", "flip_horizontal": true"#);
    let vertical = ink_of(r#", "flip_vertical": true"#);

    assert!(
        plain.0 < 60. && plain.1 < 90. && plain.3 < 140.,
        "{plain:?}"
    );
    assert_box_close(horizontal, mirrored(plain, true, false), "horizontal");
    assert_box_close(vertical, mirrored(plain, false, true), "vertical");
}

// 左右反転して90度回した画像と描画オブジェクトは、先に枠の中心で鏡に映してから回して描かれる。枠の中心は台紙の中心から外れている。絵の右の半分が上に来る。
#[test]
fn flipped_and_turned_picture_is_mirrored_before_it_turns() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let extra = r#", "rotation": 90, "flip_horizontal": true"#;
        let file = two_color_file(&dir, kind, OFF_FRAME, extra);

        let picture = Picture::of_sheet(&dir, file);

        let case = format!("{kind:?}");
        picture.assert_at(OFF_TURNED_TOP, RIGHT, &case);
        picture.assert_at(OFF_TURNED_BOTTOM, LEFT, &case);
    }
}

// 書き出したPNGでも、反転したオブジェクトは枠の中心で鏡に映して描かれる。左右と上下の両方に反転した画像と描画オブジェクトは、4つの区画が対角に入れ替わる。テキストの文字の範囲も、枠の中心について入れ替わる。
#[test]
fn flipped_objects_are_mirrored_in_the_exported_png() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let extra = r#", "flip_horizontal": true, "flip_vertical": true"#;
        let file = quarter_file(&dir, kind, extra);

        let picture = Picture::of_png(&dir, file);

        let both = [BOTTOM_RIGHT, BOTTOM_LEFT, TOP_RIGHT, TOP_LEFT];
        assert_colors(&png_quarter_colors(&picture), both, &format!("{kind:?}"));
    }
    let ink_of = |extra: &str| {
        let dir = TempDir::new().unwrap();
        ink_box(&Picture::of_png(&dir, text_file(&dir, TEXT_FRAME, extra)))
    };
    let plain = ink_of("");
    let horizontal = ink_of(r#", "flip_horizontal": true"#);
    let vertical = ink_of(r#", "flip_vertical": true"#);
    assert_box_close(horizontal, mirrored(plain, true, false), "horizontal");
    assert_box_close(vertical, mirrored(plain, false, true), "vertical");
}

// 台紙を125%で表示していても、反転のトグルを押した画像と描画オブジェクトは、枠の中で鏡に映して描かれる。枠の角の近くの色で確かめる。
#[test]
fn flipped_picture_is_mirrored_in_its_frame_at_another_zoom() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let file = quarter_file(&dir, kind, "");
        let mut runner = opened(&dir, file, &FakeDialog::default());
        press_with_shortcut_key(&mut runner, "+");
        assert!(has_label(&runner, "125%"));

        press_flip_and_check(&mut runner, &format!("{kind:?}"));
    }
}

// 画面の倍率が1.5でも、反転のトグルを押した画像と描画オブジェクトは、枠の中で鏡に映して描かれる。枠の角の近くの色で確かめる。
#[test]
fn flipped_picture_is_mirrored_in_its_frame_on_a_scaled_display() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let dialog = FakeDialog::opening(quarter_file(&dir, kind, ""));
        let mut runner = show_sheet_with_dialogs(
            dir.path(),
            (1024. * DISPLAY_SCALE, 768. * DISPLAY_SCALE),
            (600, 400),
            f64::from(DISPLAY_SCALE),
            dialog.dialogs(),
        );
        press_open(&mut runner);

        press_flip_and_check(&mut runner, &format!("{kind:?}"));
    }
}

// 反転のトグルにマウスを乗せると、トグルの名前が出る。名前はウィンドウの中に収まる。日本語と英語で確かめる。
#[test]
fn hovering_a_flip_toggle_shows_its_name_inside_the_window() {
    in_each_language(|| {
        for name in [flip_horizontally_name(), flip_vertically_name()] {
            let dir = TempDir::new().unwrap();
            let file = quarter_file(&dir, Kind::Image, "");
            let mut runner = opened(&dir, file, &FakeDialog::default());
            click_item(&mut runner, 0);
            let window = toolbar_area(&runner);
            let (x, y) = toggle(&runner, name).area.center();

            runner.move_cursor((f64::from(x), f64::from(y)));
            wait_until(&mut runner, &format!("shown: {name}"), |runner| {
                shown_label_area(runner, name).is_some()
            });

            let shown = shown_label_area(&runner, name).expect("missing the name");
            assert!(
                window.left <= shown.left && shown.right() <= window.right(),
                "{name}: {window:?} {shown:?}"
            );
        }
    });
}
