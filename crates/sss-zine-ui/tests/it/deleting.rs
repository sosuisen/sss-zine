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
