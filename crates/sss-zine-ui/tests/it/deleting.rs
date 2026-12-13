use std::time::Duration;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{
    Area, drop_files, image_areas, plain_png, sheet_area, show_sheet, wait_for_color,
};
use super::text::{click, items, labelled_areas};

const DELETE: &str = "削除";
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

fn names(runner: &TestingRunner) -> Vec<String> {
    items(runner).into_iter().map(|item| item.name).collect()
}

fn delete_buttons(runner: &TestingRunner) -> Vec<Area> {
    let mut buttons = labelled_areas(runner, DELETE);
    buttons.sort_by(|a, b| a.top.total_cmp(&b.top));
    buttons
}

fn show_three_images(dir: &TempDir) -> (TestingRunner, (f32, f32)) {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let center = sheet_area(&runner).center();
    for (name, color) in [("red.png", RED), ("green.png", GREEN), ("blue.png", BLUE)] {
        let file = plain_png(dir.path(), name, 200, color);
        drop_files(&mut runner, &[file], center);
    }
    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
    (runner, center)
}

// パネルの項目ごとに、削除のボタンがある。押すと、その項目が消え、台紙の上からもその画像が消える。いちばん上の青の項目のボタンを押すと、台紙の中央に、下の緑が見える。
#[test]
fn delete_button_of_an_item_removes_the_object_from_the_panel_and_the_sheet() {
    let dir = TempDir::new().unwrap();
    let (mut runner, center) = show_three_images(&dir);
    let buttons = delete_buttons(&runner);
    assert_eq!(buttons.len(), 3);

    click(&mut runner, buttons[0].center());

    assert_eq!(names(&runner), ["green.png", "red.png"]);
    assert_eq!(image_areas(&runner).len(), 2);
    wait_for_color(&mut runner, center, GREEN);
}

// 削除のボタンを押したままほかの項目へ動かして離しても、重ね順は変わらず、何も削除されない。ボタンを押しても、項目のドラッグは始まらない。いちばん下の赤の項目のボタンを押し、いちばん上の青の項目の上で離す。
#[test]
fn pressing_the_delete_button_does_not_start_a_drag_of_the_item() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = delete_buttons(&runner)[2].center();
    let to = items(&runner)[0].area.center();

    runner.press_cursor(point(from));
    runner.move_cursor(point(to));
    runner.sync_and_update();
    runner.release_cursor(point(to));
    runner.poll(Duration::from_millis(10), Duration::from_millis(100));

    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
}

fn point(at: (f32, f32)) -> (f64, f64) {
    (f64::from(at.0), f64::from(at.1))
}
