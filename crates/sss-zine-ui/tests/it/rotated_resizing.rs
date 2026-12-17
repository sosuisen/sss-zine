use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::drag;
use super::object_opacity::Kind;
use super::rotated_objects::two_color_file;
use super::rotated_selection::{FRAME, Screen, handle_area, selected};
use super::zooming::press_with_shortcut_key;

fn turned_image(dir: &TempDir, degrees: i32) -> TestingRunner {
    let file = two_color_file(
        dir,
        Kind::Image,
        FRAME,
        &format!(r#", "rotation": {degrees}"#),
    );
    selected(dir, file)
}

fn along(degrees: f32, length: f32) -> (f32, f32) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (length * cos, length * sin)
}

fn assert_close(actual: (f32, f32), expected: (f32, f32), case: &str) {
    assert!(
        (actual.0 - expected.0).abs() <= 1. && (actual.1 - expected.1).abs() <= 1.,
        "{case}: {actual:?} is not {expected:?}"
    );
}

fn assert_left_handle_follows_and_right_side_stays(runner: &mut TestingRunner, degrees: f32) {
    let scale = Screen::of(runner).scale;
    let left = handle_area(runner, "左のハンドル").center();
    let right = handle_area(runner, "右のハンドル").center();
    let (dx, dy) = along(degrees, -40. * scale);

    drag(runner, left, (left.0 + dx, left.1 + dy));

    assert_close(
        handle_area(runner, "左のハンドル").center(),
        (left.0 + dx, left.1 + dy),
        "left",
    );
    assert_close(handle_area(runner, "右のハンドル").center(), right, "right");
}

// 30度回した画像の左のハンドルを、画像の向きに沿って左へ40px引くと、左のハンドルはポインターの所へ動き、右のハンドルは画面の上で動かない。
#[test]
fn left_handle_of_a_turned_image_moves_while_the_right_side_stays() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_image(&dir, 30);

    assert_left_handle_follows_and_right_side_stays(&mut runner, 30.);
}

// 台紙を縮めて表示しても、45度回した画像の左のハンドルを向きに沿って引くと、左のハンドルはポインターの所へ動き、右のハンドルは画面の上で動かない。
#[test]
fn turned_resize_keeps_the_opposite_side_on_a_zoomed_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_image(&dir, 45);
    let unzoomed = Screen::of(&runner).scale;
    press_with_shortcut_key(&mut runner, "-");
    runner.sync_and_update();
    assert!(Screen::of(&runner).scale < unzoomed * 0.9);

    assert_left_handle_follows_and_right_side_stays(&mut runner, 45.);
}
