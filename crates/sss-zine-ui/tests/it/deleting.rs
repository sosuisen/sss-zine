use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::Clock;
use tempfile::TempDir;

use super::format_spacing::dialog_area;
use super::selection::{click_item, frame_areas};
use super::sheet_view::{
    Area, area_of, drop_files, image_areas, label_area, plain_png, sheet_area, show_sheet,
    show_sheet_with_clock, wait_for_color,
};
use super::text::{add_sample_text, click, items, labelled_areas, text_areas};

const DELETE: &str = "削除";
const EMPTY: &str = "オブジェクトはありません";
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

fn press_delete(runner: &mut TestingRunner, index: usize) {
    let button = delete_buttons(runner)[index];
    click(runner, button.center());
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

// 選択されていない項目の削除のボタンを押すと、その項目は選択されずに消え、ほかの項目の選択は残る。緑の項目を選んでから、赤の項目のボタンを押す。
#[test]
fn delete_button_of_an_unselected_item_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    click_item(&mut runner, 1);

    press_delete(&mut runner, 2);

    assert_eq!(names(&runner), ["blue.png", "green.png"]);
    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [false, true]);
}

// 選択されている項目を削除すると、台紙の上の選択の枠も消える。
#[test]
fn deleting_the_selected_item_removes_the_selection_frame() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    assert_eq!(frame_areas(&runner).len(), 1);

    press_delete(&mut runner, 0);

    assert!(frame_areas(&runner).is_empty());
    assert!(items(&runner).iter().all(|item| !item.is_selected));
}

// テキストオブジェクトの項目にも、削除のボタンがある。押すと、台紙の上の文字も消え、パネルに「オブジェクトはありません」と表示される。
#[test]
fn delete_button_of_a_text_item_removes_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    assert_eq!(text_areas(&runner).len(), 1);

    press_delete(&mut runner, 0);

    assert!(items(&runner).is_empty());
    assert!(text_areas(&runner).is_empty());
    assert!(label_area(&runner, |text| text == EMPTY).is_some());
}

fn role_areas(runner: &TestingRunner, role: AccessibilityRole) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.role() == role).then(|| area_of(&node))
    })
}

fn show_image_and_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let center = sheet_area(&runner).center();
    let file = plain_png(dir.path(), "red.png", 200, RED);
    drop_files(&mut runner, &[file], center);
    add_sample_text(&mut runner);
    assert_eq!(names(&runner), ["テキスト", "red.png"]);
    runner
}

// フォントのメニューの一覧が開いている間に、選択されていない項目の削除ボタンを押すと、一覧は閉じる。一覧の外でボタンを押したときと同じである。
#[test]
fn delete_button_closes_the_open_font_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image_and_text(&dir);
    let dialog = dialog_area(&runner);
    let menu = role_areas(&runner, AccessibilityRole::ComboBox)
        .into_iter()
        .find(|area| dialog.contains(area.center()))
        .expect("missing the font menu");
    click(&mut runner, menu.center());
    runner.sync_and_update();
    assert!(!role_areas(&runner, AccessibilityRole::ListBoxOption).is_empty());

    press_delete(&mut runner, 1);

    assert_eq!(names(&runner), ["テキスト"]);
    assert!(role_areas(&runner, AccessibilityRole::ListBoxOption).is_empty());
}

// フォントサイズの入力欄にフォーカスがある間に、選択されていない項目の削除ボタンを押すと、フォーカスは入力欄から外れ、テキストオブジェクトに戻る。その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn delete_button_takes_the_focus_out_of_the_font_size_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image_and_text(&dir);
    let field = point(role_areas(&runner, AccessibilityRole::TextInput)[0].center());
    runner.press_cursor(field);
    runner.sync_and_update();
    runner.release_cursor(field);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    press_delete(&mut runner, 1);
    runner.write_text("a");
    runner.sync_and_update();

    assert_eq!(names(&runner), ["テキストa"]);
}

fn three_images_with_clock(dir: &TempDir, clock: Clock) -> TestingRunner {
    let mut runner = show_sheet_with_clock(dir.path(), clock);
    let center = sheet_area(&runner).center();
    for (name, color) in [("red.png", RED), ("green.png", GREEN), ("blue.png", BLUE)] {
        let file = plain_png(dir.path(), name, 200, color);
        drop_files(&mut runner, &[file], center);
    }
    runner
}

// 削除のボタンを押してから500ms以内に押された削除のボタンは、無視される。ダブルクリックで、上に詰まった次の項目まで削除しないためである。同じ所を続けて押すと、1つだけ消える。499ms後も無視され、500ms後には、また削除できる。
#[test]
fn delete_press_within_500ms_of_the_last_delete_is_ignored() {
    let dir = TempDir::new().unwrap();
    let start = Instant::now();
    let now = Rc::new(Cell::new(start));
    let clock = Clock::new({
        let now = now.clone();
        move || now.get()
    });
    let mut runner = three_images_with_clock(&dir, clock);
    let button = delete_buttons(&runner)[0].center();

    click(&mut runner, button);
    click(&mut runner, button);
    assert_eq!(names(&runner), ["green.png", "red.png"]);

    now.set(start + Duration::from_millis(499));
    click(&mut runner, button);
    assert_eq!(names(&runner), ["green.png", "red.png"]);

    now.set(start + Duration::from_millis(500));
    click(&mut runner, button);
    assert_eq!(names(&runner), ["red.png"]);
}
