use std::path::PathBuf;

use freya::prelude::CursorIcon;
use freya_testing::prelude::*;
use image::RgbImage;
use tempfile::TempDir;

use super::dragging::{drag, point};
use super::format_spacing::replace;
use super::object_opacity::{Color, Kind, rendered, zine};
use super::opening::press_open;
use super::rotated_objects::two_color_file;
use super::rotated_selection::handle_area;
use super::saving::FakeDialog;
use super::selection::{click_item, frame_areas};
use super::sheet_view::{sheet_area, show_sheet_with_dialogs};
use super::waiting::settle;

const WINDOW: (f32, f32) = (1024., 768.);
const SELECTION: Color = [0, 120, 255];
const LEFT: Color = [230, 40, 40];
const RIGHT: Color = [40, 40, 230];
const FRAME: (i32, i32, u32, u32) = (70, 180, 160, 40);
const CENTER: (f32, f32) = (150., 200.);
const HALF: (f32, f32) = (80., 20.);
const DISPLAY_SCALES: [f32; 3] = [1., 1.25, 1.75];
const ANGLES: [i32; 3] = [45, 120, -60];
const KINDS: [Kind; 3] = [Kind::Text, Kind::Image, Kind::Drawing];

fn text_file(dir: &TempDir, text: &str, degrees: i32) -> PathBuf {
    let (x, y, width, height) = FRAME;
    zine(
        dir.path(),
        "",
        &[format!(
            r##"{{"type": "text", "x": {x}, "y": {y}, "width": {width}, "height": {height}, "font_size": 32, "bold": true, "color": "#000000", "text": "{text}", "rotation": {degrees}}}"##
        )],
        &[],
    )
}

fn file_of(dir: &TempDir, kind: Kind, degrees: i32) -> PathBuf {
    match kind {
        Kind::Text => text_file(dir, "HHH", degrees),
        _ => two_color_file(dir, kind, FRAME, &format!(r#", "rotation": {degrees}"#)),
    }
}

pub(super) fn opened_at_display_scale(
    dir: &TempDir,
    file: PathBuf,
    display_scale: f32,
) -> TestingRunner {
    let dialog = FakeDialog::opening(file);
    let mut runner = show_sheet_with_dialogs(
        dir.path(),
        (WINDOW.0 * display_scale, WINDOW.1 * display_scale),
        (600, 400),
        f64::from(display_scale),
        dialog.dialogs(),
    );
    press_open(&mut runner);
    runner
}

fn selected_at_display_scale(dir: &TempDir, file: PathBuf, display_scale: f32) -> TestingRunner {
    let mut runner = opened_at_display_scale(dir, file, display_scale);
    click_item(&mut runner, 0);
    runner.sync_and_update();
    runner
}

struct Turned {
    center: (f32, f32),
    scale: f32,
    sin_cos: (f32, f32),
}

impl Turned {
    fn of(runner: &TestingRunner, degrees: i32) -> Self {
        let sheet = sheet_area(runner);
        let scale = sheet.width / 600.;
        Self {
            center: (sheet.left + CENTER.0 * scale, sheet.top + CENTER.1 * scale),
            scale,
            sin_cos: (degrees as f32).to_radians().sin_cos(),
        }
    }

    fn at(&self, along: f32, across: f32) -> (f32, f32) {
        let (sin, cos) = self.sin_cos;
        (
            self.center.0 + (along * cos - across * sin) * self.scale,
            self.center.1 + (along * sin + across * cos) * self.scale,
        )
    }

    fn local(&self, at: (f32, f32)) -> (f32, f32) {
        let (sin, cos) = self.sin_cos;
        let (dx, dy) = (at.0 - self.center.0, at.1 - self.center.1);
        (
            (dx * cos + dy * sin) / self.scale,
            (dy * cos - dx * sin) / self.scale,
        )
    }

    fn above_the_top(&self, along: f32, display_scale: f32) -> (f32, f32) {
        let (sin, cos) = self.sin_cos;
        let edge = self.at(along, -HALF.1);
        (edge.0 + sin * display_scale, edge.1 - cos * display_scale)
    }
}

fn color_at(picture: &RgbImage, at: (f32, f32)) -> Color {
    picture.get_pixel(at.0 as u32, at.1 as u32).0
}

fn is_near(color: Color, expected: Color) -> bool {
    (0..3).all(|i| (i32::from(color[i]) - i32::from(expected[i])).abs() <= 40)
}

fn assert_line_on_the_top(
    runner: &mut TestingRunner,
    degrees: i32,
    display_scale: f32,
    case: &str,
) {
    let turned = Turned::of(runner, degrees);
    let picture = rendered(runner);
    for along in [-40., 40.] {
        let at = turned.above_the_top(along, display_scale);
        let color = color_at(&picture, at);
        assert!(
            is_near(color, SELECTION),
            "{case}, {along} along the top: {color:?} at {at:?}"
        );
    }
}

fn ink_extent(runner: &mut TestingRunner, degrees: i32) -> (f32, f32, f32, f32) {
    let turned = Turned::of(runner, degrees);
    let picture = rendered(runner);
    let radius = 115. * turned.scale;
    let mut extent = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y, pixel) in picture.enumerate_pixels() {
        let at = (x as f32 + 0.5, y as f32 + 0.5);
        let is_ink = pixel.0.iter().map(|c| u32::from(*c)).sum::<u32>() < 200;
        if !is_ink || (at.0 - turned.center.0).hypot(at.1 - turned.center.1) > radius {
            continue;
        }
        let (along, across) = turned.local(at);
        extent = (
            extent.0.min(along),
            extent.1.min(across),
            extent.2.max(along),
            extent.3.max(across),
        );
    }
    extent
}

// 画面の倍率が1でなくても、回したオブジェクトの選択の線は、回ったモデルの枠の上辺に沿って描かれる。テキスト、画像、描画オブジェクトのどれでも同じである。
#[test]
fn selection_line_of_a_turned_object_follows_the_turned_frame_at_other_display_scales() {
    for display_scale in DISPLAY_SCALES {
        for kind in KINDS {
            for degrees in ANGLES {
                let dir = TempDir::new().unwrap();
                let file = file_of(&dir, kind, degrees);
                let mut runner = selected_at_display_scale(&dir, file, display_scale);
                let case = format!("{kind:?} at {degrees} degrees, display {display_scale}");
                assert_line_on_the_top(&mut runner, degrees, display_scale, &case);
            }
        }
    }
}

// 画面の倍率が1でなくても、回した画像と描画オブジェクトの絵は、回ったモデルの枠に描かれる。枠の左半分に左の色、右半分に右の色が見える。
#[test]
fn picture_of_a_turned_object_fills_the_turned_frame_at_other_display_scales() {
    for display_scale in DISPLAY_SCALES {
        for kind in [Kind::Image, Kind::Drawing] {
            for degrees in ANGLES {
                let dir = TempDir::new().unwrap();
                let file = file_of(&dir, kind, degrees);
                let mut runner = opened_at_display_scale(&dir, file, display_scale);
                let turned = Turned::of(&runner, degrees);
                let picture = rendered(&mut runner);
                let case = format!("{kind:?} at {degrees} degrees, display {display_scale}");
                for (along, across, expected) in [
                    (-70., -15., LEFT),
                    (-70., 15., LEFT),
                    (70., -15., RIGHT),
                    (70., 15., RIGHT),
                ] {
                    let color = color_at(&picture, turned.at(along, across));
                    assert!(
                        is_near(color, expected),
                        "{case} at ({along}, {across}): {color:?}"
                    );
                }
            }
        }
    }
}

// 画面の倍率が1でなくても、回したテキストの文字は、回ったモデルの枠の中に、倍率1と同じ所に描かれる。
#[test]
fn letters_of_a_turned_text_are_drawn_where_they_are_at_display_scale_1() {
    for degrees in ANGLES {
        let dir = TempDir::new().unwrap();
        let file = text_file(&dir, "HHH", degrees);
        let mut runner = opened_at_display_scale(&dir, file, 1.);
        let expected = ink_extent(&mut runner, degrees);
        for display_scale in [1.25, 1.75] {
            let dir = TempDir::new().unwrap();
            let file = text_file(&dir, "HHH", degrees);
            let mut runner = opened_at_display_scale(&dir, file, display_scale);
            let actual = ink_extent(&mut runner, degrees);
            let close = [
                (actual.0, expected.0),
                (actual.1, expected.1),
                (actual.2, expected.2),
                (actual.3, expected.3),
            ]
            .iter()
            .all(|(a, e)| (a - e).abs() <= 2.);
            assert!(
                close
                    && actual.0 >= -HALF.0
                    && actual.2 <= HALF.0
                    && actual.1 >= -HALF.1
                    && actual.3 <= HALF.1,
                "{degrees} degrees, display {display_scale}: {actual:?} is not {expected:?}"
            );
        }
    }
}

// 画面の倍率が1でなくても、回したテキストは、倍率1と同じ幅で折り返す。枠に1行で入る文は1行のまま、入らない文は倍率1と同じ行数になる。
#[test]
fn turned_text_wraps_at_the_width_of_its_frame_at_other_display_scales() {
    for text in ["HH HH", "HH HH HH HH"] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_at_display_scale(&dir, text_file(&dir, text, 45), 1.);
        let (_, top, _, bottom) = ink_extent(&mut runner, 45);
        let expected = bottom - top;
        for display_scale in [1.25, 1.75] {
            let dir = TempDir::new().unwrap();
            let file = text_file(&dir, text, 45);
            let mut runner = opened_at_display_scale(&dir, file, display_scale);
            let (_, top, _, bottom) = ink_extent(&mut runner, 45);
            assert!(
                (bottom - top - expected).abs() <= 2.,
                "{text} on display {display_scale}: the letters are {} high, not {expected}",
                bottom - top
            );
        }
    }
}

fn moves_when_dragged_from(kind: Kind, display_scale: f32, along: f32, across: f32) -> bool {
    let dir = TempDir::new().unwrap();
    let file = file_of(&dir, kind, 45);
    let mut runner = selected_at_display_scale(&dir, file, display_scale);
    let from = Turned::of(&runner, 45).at(along, across);
    let before = frame_areas(&runner)[0];
    drag(&mut runner, from, (from.0 + 20., from.1 + 30.));
    click_item(&mut runner, 0);
    let after = frame_areas(&runner)[0];
    (after.left - before.left).abs() > 1. || (after.top - before.top).abs() > 1.
}

// 画面の倍率が1でなくても、回した画像と描画オブジェクトは、回ったモデルの枠の内側を押してドラッグすると動く。枠の外側からドラッグしても動かない。動いたかは、パネルで選び直した枠で確かめる。
#[test]
fn turned_picture_is_dragged_inside_its_turned_frame_at_other_display_scales() {
    for display_scale in DISPLAY_SCALES {
        for kind in [Kind::Image, Kind::Drawing] {
            let case = format!("{kind:?}, display {display_scale}");
            assert!(
                moves_when_dragged_from(kind, display_scale, -60., 0.),
                "{case}: inside"
            );
            assert!(
                !moves_when_dragged_from(kind, display_scale, 40., -40.),
                "{case}: outside"
            );
        }
    }
}

// 画面の倍率が1でなくても、選択した回したテキストの、回ったモデルの枠の内側では、カーソルが文字の形になる。枠から離れた外側では、ふつうの形である。
#[test]
fn turned_text_takes_the_pointer_inside_its_turned_frame_at_other_display_scales() {
    for display_scale in DISPLAY_SCALES {
        let dir = TempDir::new().unwrap();
        let file = file_of(&dir, Kind::Text, 45);
        let mut runner = selected_at_display_scale(&dir, file, display_scale);
        let turned = Turned::of(&runner, 45);
        runner.move_cursor(point(turned.at(-60., 0.)));
        assert_eq!(
            runner.cursor_icon(),
            CursorIcon::Text,
            "display {display_scale}: inside"
        );
        runner.move_cursor(point(turned.at(40., -40.)));
        assert_eq!(
            runner.cursor_icon(),
            CursorIcon::Default,
            "display {display_scale}: outside"
        );
    }
}

// 画面の倍率が1でなくても、回したテキストのつかむ帯は、回ったモデルの枠の4つの辺のすぐ外にある。帯の上では、カーソルが移動の形になり、帯より外では、ふつうの形である。
#[test]
fn turned_text_is_grabbed_just_outside_its_turned_frame_at_other_display_scales() {
    for display_scale in DISPLAY_SCALES {
        let dir = TempDir::new().unwrap();
        let file = file_of(&dir, Kind::Text, 45);
        let mut runner = selected_at_display_scale(&dir, file, display_scale);
        let turned = Turned::of(&runner, 45);
        for (along, across) in [
            (-40., -HALF.1 - 4.),
            (40., HALF.1 + 4.),
            (-HALF.0 - 4., 10.),
            (HALF.0 + 4., -10.),
        ] {
            runner.move_cursor(point(turned.at(along, across)));
            assert_eq!(
                runner.cursor_icon(),
                CursorIcon::Move,
                "display {display_scale} at ({along}, {across})"
            );
        }
        for (along, across) in [
            (-40., -HALF.1 - 15.),
            (40., HALF.1 + 15.),
            (-HALF.0 - 15., 10.),
            (HALF.0 + 15., -10.),
        ] {
            runner.move_cursor(point(turned.at(along, across)));
            assert_eq!(
                runner.cursor_icon(),
                CursorIcon::Default,
                "display {display_scale} at ({along}, {across})"
            );
        }
    }
}

// 画面の倍率が1でなくても、回転のハンドルを引いている途中の選択の線は、回ったモデルの枠に沿って描かれる。
#[test]
fn selection_line_follows_the_frame_while_the_rotate_handle_is_dragged_at_a_scaled_display() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let file = file_of(&dir, kind, 0);
        let mut runner = selected_at_display_scale(&dir, file, 1.75);
        let handle = handle_area(&runner, "回転のハンドル").center();
        let turned = Turned::of(&runner, 45);
        let local = Turned::of(&runner, 0).local(handle);
        runner.press_cursor(point(handle));
        runner.move_cursor(point(turned.at(local.0, local.1)));
        runner.sync_and_update();

        assert_line_on_the_top(&mut runner, 45, 1.75, &format!("{kind:?}"));
    }
}

// 画面の倍率が1でなくても、角度の欄に打ってEnterで確定した角度で回したオブジェクトの選択の線は、回ったモデルの枠に沿って描かれる。
#[test]
fn selection_line_follows_the_frame_turned_with_the_angle_field_at_a_scaled_display() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let file = file_of(&dir, kind, 0);
        let mut runner = selected_at_display_scale(&dir, file, 1.75);

        replace(&mut runner, "角度", "45");
        runner.press_key(Key::Named(NamedKey::Enter));
        settle(&mut runner);

        assert_line_on_the_top(&mut runner, 45, 1.75, &format!("{kind:?}"));
    }
}
