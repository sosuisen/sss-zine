use tempfile::TempDir;

use super::dragging::drag;
use super::object_opacity::Kind;
use super::rotated_objects::two_color_file;
use super::rotated_selection::{FRAME, Screen, handle_area, selected};

fn turned_image(dir: &TempDir, degrees: i32) -> freya_testing::prelude::TestingRunner {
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

// 30度回した画像の左のハンドルを、画像の向きに沿って左へ40px引くと、左のハンドルはポインターの所へ動き、右のハンドルは画面の上で動かない。
#[test]
fn left_handle_of_a_turned_image_moves_while_the_right_side_stays() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_image(&dir, 30);
    let scale = Screen::of(&runner).scale;
    let left = handle_area(&runner, "左のハンドル").center();
    let right = handle_area(&runner, "右のハンドル").center();
    let (dx, dy) = along(30., -40. * scale);

    drag(&mut runner, left, (left.0 + dx, left.1 + dy));

    assert_close(
        handle_area(&runner, "左のハンドル").center(),
        (left.0 + dx, left.1 + dy),
        "left",
    );
    assert_close(
        handle_area(&runner, "右のハンドル").center(),
        right,
        "right",
    );
}
