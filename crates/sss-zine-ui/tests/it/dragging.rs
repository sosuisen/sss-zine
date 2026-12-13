use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::selection::{click_item, frame_areas};
use super::sheet_view::{
    Area, assert_near, drop_files, image_areas, png, sheet_area, show_sheet,
    show_sheet_at_display_scale,
};

pub(super) fn point(at: (f32, f32)) -> (f64, f64) {
    (f64::from(at.0), f64::from(at.1))
}

pub(super) fn drag(runner: &mut TestingRunner, from: (f32, f32), to: (f32, f32)) {
    runner.press_cursor(point(from));
    runner.move_cursor(point(to));
    runner.sync_and_update();
    runner.release_cursor(point(to));
    runner.sync_and_update();
}

fn assert_moved(after: Area, before: Area, by: (f32, f32)) {
    assert_near(after.left, before.left + by.0);
    assert_near(after.top, before.top + by.1);
    assert_near(after.width, before.width);
    assert_near(after.height, before.height);
}

// 選択されている画像をドラッグすると、画像は、カーソルが動いた分だけ動く。選択の枠も一緒に動く。
#[test]
fn dragged_image_moves_by_the_movement_of_the_cursor() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = image_areas(&runner)[0];

    drag(
        &mut runner,
        (center.0 + 30., center.1 - 20.),
        (center.0 + 80., center.1 + 50.),
    );

    assert_moved(image_areas(&runner)[0], before, (50., 70.));
    assert_moved(frame_areas(&runner)[0], before, (50., 70.));
}

// 縮めて表示された台紙でも、画像は、カーソルが動いた分だけ画面の上で動く。
#[test]
fn dragged_image_follows_the_cursor_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (2000, 1500));
    let file = png(dir.path(), "sample.png", 400, 200);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = image_areas(&runner)[0];
    assert!(before.width < 400.);

    drag(&mut runner, center, (center.0 + 60., center.1 - 40.));

    assert_moved(image_areas(&runner)[0], before, (60., -40.));
}

// 拡大率が150%の画面でも、画像は、カーソルが動いた分だけ動く。
#[test]
fn dragged_image_follows_the_cursor_on_a_display_scaled_to_150_percent() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_at_display_scale(dir.path(), (1536., 1152.), (600, 400), 1.5);
    let file = png(dir.path(), "sample.png", 200, 100);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = image_areas(&runner)[0];

    drag(&mut runner, center, (center.0 + 90., center.1 + 30.));

    assert_moved(image_areas(&runner)[0], before, (90., 30.));
}

// ドラッグの途中でも、画像はカーソルに付いて動く。ボタンを離した後は、カーソルを動かしても動かない。
#[test]
fn image_moves_during_the_drag_and_stops_after_the_release() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = image_areas(&runner)[0];

    runner.press_cursor(point(center));
    runner.move_cursor(point((center.0 + 20., center.1)));
    runner.sync_and_update();
    assert_moved(image_areas(&runner)[0], before, (20., 0.));
    runner.move_cursor(point((center.0 + 45., center.1 + 10.)));
    runner.sync_and_update();
    assert_moved(image_areas(&runner)[0], before, (45., 10.));
    runner.release_cursor(point((center.0 + 45., center.1 + 10.)));
    runner.sync_and_update();
    runner.move_cursor(point((center.0 + 200., center.1 + 100.)));
    runner.sync_and_update();

    assert_moved(image_areas(&runner)[0], before, (45., 10.));
}

// 選択されていない画像の上でドラッグしても、どの画像も動かない。2枚を離してドロップすると、2枚目が選択されている。1枚目の上でドラッグする。
#[test]
fn dragging_on_an_image_that_is_not_selected_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    let first = (center.0 - 150., center.1 - 100.);
    drop_files(&mut runner, std::slice::from_ref(&file), first);
    drop_files(&mut runner, &[file], (center.0 + 150., center.1 + 100.));
    let before = image_areas(&runner);

    drag(&mut runner, first, (first.0 + 50., first.1 + 50.));

    let after = image_areas(&runner);
    assert_moved(after[0], before[0], (0., 0.));
    assert_moved(after[1], before[1], (0., 0.));
}

// 台紙の、画像のない所でドラッグしても、選択されている画像は動かない。
#[test]
fn dragging_on_the_empty_sheet_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let sheet = sheet_area(&runner);
    drop_files(&mut runner, &[file], sheet.center());
    let before = image_areas(&runner)[0];
    let empty = (sheet.left + 20., sheet.top + 20.);

    drag(&mut runner, empty, (empty.0 + 50., empty.1 + 50.));

    assert_moved(image_areas(&runner)[0], before, (0., 0.));
}

// 選択されている画像は、上に別の画像が重なった所をつかんでも動く。上の画像は動かない。2枚を同じ位置にドロップしてから、下の画像を選択して、中央をドラッグする。
#[test]
fn selected_image_under_another_image_moves_when_dragged() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, std::slice::from_ref(&file), center);
    drop_files(&mut runner, &[file], center);
    click_item(&mut runner, 1);
    let before = image_areas(&runner);

    drag(&mut runner, center, (center.0 + 40., center.1 + 25.));

    let after = image_areas(&runner);
    assert_moved(after[0], before[0], (40., 25.));
    assert_moved(after[1], before[1], (0., 0.));
}

pub(super) fn send_right_button(runner: &mut TestingRunner, name: MouseEventName, at: (f32, f32)) {
    runner.send_event(PlatformEvent::Mouse {
        name,
        cursor: point(at).into(),
        button: Some(MouseButton::Right),
    });
    runner.sync_and_update();
}

// 画像がなく、何も選択されていない台紙の上でドラッグしても、何も起きない。
#[test]
fn dragging_on_a_sheet_without_images_does_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let center = sheet_area(&runner).center();

    drag(&mut runner, center, (center.0 + 50., center.1 + 50.));

    assert!(image_areas(&runner).is_empty());
}

// 右のボタンを押してカーソルを動かしても、選択されている画像は動かない。
#[test]
fn right_button_does_not_start_a_drag() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = image_areas(&runner)[0];

    send_right_button(&mut runner, MouseEventName::MouseDown, center);
    runner.move_cursor(point((center.0 + 50., center.1 + 30.)));
    runner.sync_and_update();

    assert_moved(image_areas(&runner)[0], before, (0., 0.));
}

// ドラッグの途中で右のボタンを押して離しても、ドラッグは続く。
#[test]
fn releasing_the_right_button_does_not_end_the_drag() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = image_areas(&runner)[0];

    runner.press_cursor(point(center));
    runner.move_cursor(point((center.0 + 20., center.1)));
    runner.sync_and_update();
    send_right_button(
        &mut runner,
        MouseEventName::MouseUp,
        (center.0 + 20., center.1),
    );
    runner.move_cursor(point((center.0 + 50., center.1 + 30.)));
    runner.sync_and_update();

    assert_moved(image_areas(&runner)[0], before, (50., 30.));
}

// オブジェクトパネルのスクロールバーの上でボタンを離しても、ドラッグは終わる。その後にカーソルを動かしても、画像は動かない。8枚をドロップして、パネルにスクロールバーを出す。
#[test]
fn drag_ends_when_the_button_is_released_over_the_scrollbar_of_the_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    for _ in 0..8 {
        drop_files(&mut runner, std::slice::from_ref(&file), center);
    }
    let scrollbar = (1024. - 4., 30.);

    runner.press_cursor(point(center));
    runner.move_cursor(point(scrollbar));
    runner.sync_and_update();
    runner.release_cursor(point(scrollbar));
    runner.sync_and_update();
    let released = image_areas(&runner)[7];
    runner.move_cursor(point(center));
    runner.sync_and_update();

    assert_moved(image_areas(&runner)[7], released, (0., 0.));
}
