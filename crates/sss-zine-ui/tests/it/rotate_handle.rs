use std::{cell::Cell, fs, rc::Rc};

use freya_testing::prelude::*;
use sss_zine_ui::RotateCursor;
use tempfile::TempDir;

use super::dragging::{drag, point};
use super::format_spacing::input;
use super::object_opacity::{KINDS, Kind};
use super::rotated_objects::{assert_box_near, box_in, text_file, turned_box, two_color_file};
use super::rotated_selection::{FRAME, Screen, handle_area, selected, turned};
use super::scrolling::send_space;
use super::selection::click_item;
use super::sheet_view::{painted_color, send_shift, start_opening_with_rotate_cursor};
use super::zooming::press_with_shortcut_key;

const CENTER: (f32, f32) = (300., 170.);
const TOP_MIDDLE: (f32, f32) = (300., 150.);
const ROTATE_HANDLE: &str = "回転のハンドル";
const TURNED_ONLY: (f32, f32) = (300., 100.);

fn turned_object(dir: &TempDir, kind: Kind, degrees: i32) -> TestingRunner {
    let extra = format!(r#", "rotation": {degrees}"#);
    let file = match kind {
        Kind::Text => text_file(dir, FRAME, &extra),
        Kind::Image | Kind::Drawing => two_color_file(dir, kind, FRAME, &extra),
    };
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

// 回転のハンドルの上で、画面がOSに頼むカーソルは、ほかのどこでも使わない、四方の矢印の形である。回転のカーソルは、この形の代わりに出る。
#[test]
fn cursor_on_the_rotate_handle_is_the_four_way_arrows_that_nothing_else_uses() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Image, 30);

    runner.move_cursor(point(handle_area(&runner, ROTATE_HANDLE).center()));

    assert_eq!(runner.cursor_icon(), CursorIcon::AllScroll);
}

fn shown_with_rotate_cursor(dir: &TempDir, shown: Rc<Cell<u32>>) -> TestingRunner {
    let file = two_color_file(dir, Kind::Image, FRAME, "");
    let rotate_cursor = RotateCursor::new(move || shown.set(shown.get() + 1));
    let mut runner = start_opening_with_rotate_cursor(dir.path(), file, rotate_cursor);
    click_item(&mut runner, 0);
    runner
}

// 回転のハンドルにポインターが入ると、回転のカーソルを出すよう頼む。
#[test]
fn pointer_entering_the_rotate_handle_asks_for_the_rotate_cursor() {
    let dir = TempDir::new().unwrap();
    let shown = Rc::new(Cell::new(0));
    let mut runner = shown_with_rotate_cursor(&dir, shown.clone());
    assert_eq!(shown.get(), 0);

    runner.move_cursor(point(handle_area(&runner, ROTATE_HANDLE).center()));

    assert_eq!(shown.get(), 1);
}

// 回転のハンドルを押して動かしている間は、ポインターがハンドルを離れても、カーソルは四方の矢印のままである。放すと、元に戻る。
#[test]
fn cursor_stays_the_four_way_arrows_while_the_rotate_handle_is_dragged() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Image, 0);
    let handle = handle_area(&runner, ROTATE_HANDLE).center();
    let away = (handle.0 + 80., handle.1 + 40.);
    runner.move_cursor(point(handle));
    runner.press_cursor(point(handle));

    runner.move_cursor(point(away));
    assert_eq!(runner.cursor_icon(), CursorIcon::AllScroll);

    runner.release_cursor(point(away));
    runner.move_cursor(point((away.0 + 1., away.1)));
    assert_ne!(runner.cursor_icon(), CursorIcon::AllScroll);
}

// 回転のハンドルを引いている間は、カーソルの形を持つほかの要素（リサイズのハンドル）の上を通っても、カーソルは四方の矢印のままである。
#[test]
fn cursor_stays_the_four_way_arrows_over_a_resize_handle_while_the_rotate_handle_is_dragged() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Image, 0);
    let handle = handle_area(&runner, ROTATE_HANDLE).center();
    let top_middle = Screen::of(&runner).at(TOP_MIDDLE);
    runner.move_cursor(point(handle));
    runner.press_cursor(point(handle));

    runner.move_cursor(point(top_middle));

    assert_eq!(runner.cursor_icon(), CursorIcon::AllScroll);
    runner.release_cursor(point(top_middle));
}

// スペースキーを押している間（パンの間）は、ポインターが回転のハンドルに入っても、回転のカーソルを頼まない。
#[test]
fn pointer_entering_the_rotate_handle_while_the_space_key_is_held_does_not_ask_for_the_rotate_cursor()
 {
    let dir = TempDir::new().unwrap();
    let shown = Rc::new(Cell::new(0));
    let mut runner = shown_with_rotate_cursor(&dir, shown.clone());
    let handle = handle_area(&runner, ROTATE_HANDLE).center();
    runner.move_cursor(point((handle.0 + 60., handle.1 + 60.)));
    send_space(&mut runner, KeyboardEventName::KeyDown);

    runner.move_cursor(point(handle));

    assert_eq!(shown.get(), 0);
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

    let to = turned_on_screen(&runner, pressed, 45.);

    drag(&mut runner, pressed, to);

    assert_turned_to(&runner, 75.);
}

// Shiftを押しながら回転のハンドルを引くと、角度は15度の倍数に丸められる。縦横比固定の設定には、左右されない。30度の画像を37度引くと、67度に近い60度になる。
#[test]
fn shift_turns_by_multiples_of_15_degrees_whatever_the_ratio_setting() {
    for keeps_ratio in [false, true] {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("settings.json"),
            format!(r#"{{"sheet_width": 600, "sheet_height": 400, "keeps_ratio": {keeps_ratio}}}"#),
        )
        .unwrap();
        let mut runner = turned_object(&dir, Kind::Image, 30);
        let pressed = handle_area(&runner, ROTATE_HANDLE).center();
        let to = turned_on_screen(&runner, pressed, 37.);
        send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);

        drag(&mut runner, pressed, to);

        assert_turned_to(&runner, 60.);
    }
}

// テキストオブジェクトと描画オブジェクトも、画像と同じに、回転のハンドルを引くと中心のまわりに回る。45度のオブジェクトを-60度引くと、-15度になる。
#[test]
fn every_kind_of_object_turns_with_the_rotate_handle() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = turned_object(&dir, kind, 45);
        let pressed = handle_area(&runner, ROTATE_HANDLE).center();
        let to = turned_on_screen(&runner, pressed, -60.);

        drag(&mut runner, pressed, to);

        assert_turned_to(&runner, -15.);
    }
}

// 回転のハンドルで角度だけを変えたときも、回った形の中をつかめる。0度の画像を90度回すと、回す前の枠の外で、回った形の中にある所を押して、画像を動かせる。
#[test]
fn object_turned_with_the_handle_is_grabbed_inside_its_new_shape() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Image, 0);
    let pressed = handle_area(&runner, ROTATE_HANDLE).center();
    let to = turned_on_screen(&runner, pressed, 90.);
    drag(&mut runner, pressed, to);
    let before = handle_area(&runner, "上のハンドル").center();
    let grabbed = Screen::of(&runner).at(TURNED_ONLY);

    drag(&mut runner, grabbed, (grabbed.0 + 20., grabbed.1 + 30.));

    assert_close(
        handle_area(&runner, "上のハンドル").center(),
        (before.0 + 20., before.1 + 30.),
    );
}

// 台紙を縮めて表示しても、回転のハンドルは、回った枠の上の辺の真ん中から画面で24px外にあり、引くと中心のまわりに回る。-40度の描画オブジェクトを100度引くと、60度になる。
#[test]
fn rotate_handle_works_on_a_zoomed_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Drawing, -40);
    let unzoomed = Screen::of(&runner).scale;
    press_with_shortcut_key(&mut runner, "-");
    runner.sync_and_update();
    assert!(Screen::of(&runner).scale < unzoomed * 0.9);
    assert_turned_to(&runner, -40.);
    let pressed = handle_area(&runner, ROTATE_HANDLE).center();
    let to = turned_on_screen(&runner, pressed, 100.);

    drag(&mut runner, pressed, to);

    assert_turned_to(&runner, 60.);
}

// 回転のハンドルは、台紙の外に出ても描かれ、押して引ける。台紙の上の端に置いた画像では、ハンドルは台紙の上の外にあり、右へ引くと画像が回る。表示の範囲の端で切られないように、台紙を縮めて表示して確かめる。
#[test]
fn rotate_handle_outside_the_sheet_can_be_dragged() {
    let dir = TempDir::new().unwrap();
    let file = two_color_file(&dir, Kind::Image, (200, 4, 200, 40), "");
    let mut runner = selected(&dir, file);
    press_with_shortcut_key(&mut runner, "-");
    runner.sync_and_update();
    let pressed = handle_area(&runner, ROTATE_HANDLE).center();
    assert!(pressed.1 < Screen::of(&runner).at((0., 0.)).1);
    let top_before = handle_area(&runner, "上のハンドル").center();

    drag(&mut runner, pressed, (pressed.0 + 60., pressed.1));

    let top_after = handle_area(&runner, "上のハンドル").center();
    assert!(
        top_after.0 > top_before.0 + 5.,
        "{top_after:?} {top_before:?}"
    );
}

// 回転のハンドルで角度だけを変えると、画像と描画オブジェクトの配置の範囲は、新しい角度で回した枠をちょうど囲む四角になる。30度のオブジェクトを45度引いて、75度にする。
#[test]
fn turning_with_the_handle_lays_out_the_object_over_its_new_turned_frame() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let mut runner = turned_object(&dir, kind, 30);
        let pressed = handle_area(&runner, ROTATE_HANDLE).center();
        let to = turned_on_screen(&runner, pressed, 45.);

        drag(&mut runner, pressed, to);

        assert_box_near(
            box_in(&runner, kind, 600.),
            turned_box(FRAME, FRAME.3 as f32, 75.),
            &format!("{kind:?}"),
        );
    }
}

// 回転のハンドルは丸く、四角いリサイズのハンドルと見分けられる。ハンドルの四角の角には、枠の色が塗られず、すぐ外と同じ色のままである。
#[test]
fn rotate_handle_is_round() {
    let dir = TempDir::new().unwrap();
    let mut runner = turned_object(&dir, Kind::Image, 0);
    let area = handle_area(&runner, ROTATE_HANDLE);

    let corner = painted_color(&mut runner, (area.left + 0.5, area.top + 0.5));
    let outside = painted_color(&mut runner, (area.left - 2.5, area.top - 2.5));

    assert_eq!(corner, outside);
}

// 回転のハンドルで回すと、オブジェクトパネルの角度の欄も、その角度になる。30度の画像、テキストオブジェクト、描画オブジェクトを45度引くと、欄は30から75のあたりになる。
#[test]
fn angle_field_follows_the_angle_turned_with_the_rotate_handle() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = turned_object(&dir, kind, 30);
        assert_eq!(input(&runner, "角度").text, "30", "{kind:?}");
        let pressed = handle_area(&runner, ROTATE_HANDLE).center();
        let to = turned_on_screen(&runner, pressed, 45.);

        drag(&mut runner, pressed, to);

        let shown: f32 = input(&runner, "角度").text.parse().unwrap();
        assert!((shown - 75.).abs() <= 1., "{kind:?} {shown}");
    }
}
