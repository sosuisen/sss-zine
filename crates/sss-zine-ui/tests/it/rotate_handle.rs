use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::{drag, point};
use super::object_opacity::Kind;
use super::rotated_objects::two_color_file;
use super::rotated_selection::{FRAME, Screen, handle_area, selected, turned};

const CENTER: (f32, f32) = (300., 170.);
const TOP_MIDDLE: (f32, f32) = (300., 150.);
const ROTATE_HANDLE: &str = "回転のハンドル";

fn turned_object(dir: &TempDir, kind: Kind, degrees: i32) -> TestingRunner {
    let file = two_color_file(dir, kind, FRAME, &format!(r#", "rotation": {degrees}"#));
    selected(dir, file)
}

fn assert_close(actual: (f32, f32), expected: (f32, f32)) {
    assert!(
        (actual.0 - expected.0).abs() <= 1. && (actual.1 - expected.1).abs() <= 1.,
        "{actual:?} is not {expected:?}"
    );
}

fn expected_handle(runner: &TestingRunner, degrees: f32) -> (f32, f32) {
    let top = Screen::of(runner).at(turned(TOP_MIDDLE, CENTER, degrees));
    let (sin, cos) = degrees.to_radians().sin_cos();
    (top.0 + 24. * sin, top.1 - 24. * cos)
}

// 回転のハンドルは、回った枠の上の辺の真ん中から、画面の上で24px、枠の外へ離れた所にある。30度回した画像で確かめる。
#[test]
fn rotate_handle_is_24_pixels_outside_the_middle_of_the_turned_top_side() {
    let dir = TempDir::new().unwrap();
    let runner = turned_object(&dir, Kind::Image, 30);

    assert_close(
        handle_area(&runner, ROTATE_HANDLE).center(),
        expected_handle(&runner, 30.),
    );
}

// 回転のハンドルの上のカーソルは、つかむ手の形である。
#[test]
fn cursor_on_the_rotate_handle_is_a_grabbing_hand() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Image, 30);

    runner.move_cursor(point(handle_area(&runner, ROTATE_HANDLE).center()));

    assert_eq!(runner.cursor_icon(), CursorIcon::Grab);
}

fn turned_on_screen(runner: &TestingRunner, point: (f32, f32), degrees: f32) -> (f32, f32) {
    turned(point, Screen::of(runner).at(CENTER), degrees)
}

fn assert_turned_to(runner: &TestingRunner, degrees: f32) {
    assert_close(
        handle_area(runner, ROTATE_HANDLE).center(),
        expected_handle(runner, degrees),
    );
    assert_close(
        handle_area(runner, "上のハンドル").center(),
        Screen::of(runner).at(turned(TOP_MIDDLE, CENTER, degrees)),
    );
}

// 回転のハンドルを、ハンドルの端を押して、中心のまわりに45度引くと、30度の画像は75度になる。押した瞬間に、角度は跳ばない。
#[test]
fn dragging_the_rotate_handle_turns_the_object_around_its_center() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Image, 30);
    let handle = handle_area(&runner, ROTATE_HANDLE).center();
    let pressed = (handle.0 + 3., handle.1 + 2.);

    drag(
        &mut runner,
        pressed,
        turned_on_screen(&runner, pressed, 45.),
    );

    assert_turned_to(&runner, 75.);
}
