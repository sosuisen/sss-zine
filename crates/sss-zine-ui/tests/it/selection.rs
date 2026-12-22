use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{
    Area, area_of, drop_files, image_areas, painted_color, plain_png, png, sheet_area, show_sheet,
};
use super::text::{click, labelled_areas};
use super::waiting::settle;

const FRAME: &str = "選択の枠";
const FRAME_COLOR: [u8; 3] = [0, 120, 255];
const ITEM_COLOR: [u8; 3] = [45, 45, 45];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];

struct Item {
    area: Area,
    is_selected: bool,
}

fn items(runner: &TestingRunner) -> Vec<Item> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListItem).then(|| Item {
            area: area_of(&node),
            is_selected: accessibility.builder.is_selected() == Some(true),
        })
    })
}

fn selected_flags(runner: &TestingRunner) -> Vec<bool> {
    items(runner).iter().map(|item| item.is_selected).collect()
}

fn item_colors(runner: &mut TestingRunner) -> Vec<[u8; 3]> {
    items(runner)
        .iter()
        .map(|item| (item.area.left + 2., item.area.top + 2.))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|point| painted_color(runner, point))
        .collect()
}

pub(super) fn frame_areas(runner: &TestingRunner) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.label() == Some(FRAME)).then(|| area_of(&node))
    })
}

pub(super) fn click_item(runner: &mut TestingRunner, index: usize) {
    let (x, y) = items(runner)[index].area.center();
    runner.click_cursor((f64::from(x), f64::from(y)));
    settle(runner);
}

pub(super) fn show_caret(runner: &mut TestingRunner) {
    let handle = labelled_areas(runner, "左上のハンドル")[0].center();
    click(runner, handle);
    settle(runner);
}

fn assert_same_area(actual: Area, expected: Area) {
    assert!(
        (actual.left - expected.left).abs() <= 1.
            && (actual.top - expected.top).abs() <= 1.
            && (actual.width - expected.width).abs() <= 1.
            && (actual.height - expected.height).abs() <= 1.,
        "the areas differ"
    );
}

// ドロップした画像の項目は、オブジェクトパネルで選択の表示になる。2枚をドロップした後は、上の項目（2枚目）だけが選択の表示で、背景が青い。
#[test]
fn item_of_the_dropped_image_is_shown_as_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 50);
    let point = sheet_area(&runner).center();

    drop_files(&mut runner, std::slice::from_ref(&file), point);
    drop_files(&mut runner, &[file], point);

    assert_eq!(selected_flags(&runner), [true, false]);
    assert_eq!(item_colors(&mut runner), [FRAME_COLOR, ITEM_COLOR]);
}

// オブジェクトパネルで項目をクリックすると、その項目が選択の表示になる。2枚をドロップした後に下の項目（1枚目）をクリックすると、下の項目だけが選択の表示になり、背景が青くなる。
#[test]
fn clicked_item_is_shown_as_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 50);
    let point = sheet_area(&runner).center();
    drop_files(&mut runner, std::slice::from_ref(&file), point);
    drop_files(&mut runner, &[file], point);

    click_item(&mut runner, 1);

    assert_eq!(selected_flags(&runner), [false, true]);
    assert_eq!(item_colors(&mut runner), [ITEM_COLOR, FRAME_COLOR]);
}

// 画像がないときは、選択の枠は表示されない。
#[test]
fn selection_frame_is_not_shown_while_nothing_is_selected() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    assert!(frame_areas(&runner).is_empty());
}

// 選択の枠は、選択されている画像と同じ位置に、同じ大きさで、1つだけ表示される。大きさの違う2枚を別の位置にドロップした後は、枠は2枚目の画像に重なる。
#[test]
fn selection_frame_surrounds_the_selected_image() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let first = png(dir.path(), "first.png", 100, 50);
    let second = png(dir.path(), "second.png", 60, 80);
    let (x, y) = sheet_area(&runner).center();

    drop_files(&mut runner, &[first], (x - 100., y - 50.));
    drop_files(&mut runner, &[second], (x + 100., y + 50.));

    let images = image_areas(&runner);
    let frames = frame_areas(&runner);
    assert_eq!(frames.len(), 1);
    assert_same_area(frames[0], images[1]);
}

// 縮めて表示された台紙でも、選択の枠は、選択されている画像に重なる。2000px×1500pxの台紙は、1024px×768pxのウィンドウでは縮めて表示される。
#[test]
fn selection_frame_surrounds_the_selected_image_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (2000, 1500));
    let file = png(dir.path(), "sample.png", 400, 200);
    let point = sheet_area(&runner).center();

    drop_files(&mut runner, &[file], point);

    let images = image_areas(&runner);
    let frames = frame_areas(&runner);
    assert_eq!(frames.len(), 1);
    assert!(images[0].width < 400.);
    assert_same_area(frames[0], images[0]);
}

// 項目をクリックすると、選択の枠は、クリックした項目の画像に移る。
#[test]
fn selection_frame_moves_to_the_image_of_the_clicked_item() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let first = png(dir.path(), "first.png", 100, 50);
    let second = png(dir.path(), "second.png", 60, 80);
    let (x, y) = sheet_area(&runner).center();
    drop_files(&mut runner, &[first], (x - 100., y - 50.));
    drop_files(&mut runner, &[second], (x + 100., y + 50.));

    click_item(&mut runner, 1);

    let images = image_areas(&runner);
    let frames = frame_areas(&runner);
    assert_eq!(frames.len(), 1);
    assert_same_area(frames[0], images[0]);
}

// 選択の枠は、上に重なった画像に隠れない。赤い画像の右下に緑の画像を重ねてから、下の赤い画像を選択する。赤い画像の下の辺のすぐ外側は、緑の画像の中にあるが、枠の色で描かれる。
#[test]
fn selection_frame_is_painted_over_the_images_above_the_selected_image() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let red = plain_png(dir.path(), "red.png", 200, RED);
    let green = plain_png(dir.path(), "green.png", 200, GREEN);
    let (x, y) = sheet_area(&runner).center();
    drop_files(&mut runner, &[red], (x, y));
    drop_files(&mut runner, &[green], (x + 40., y + 40.));
    let below_the_red_image = (x + 50., y + 101.);
    assert_eq!(painted_color(&mut runner, below_the_red_image), GREEN);

    click_item(&mut runner, 1);

    assert_eq!(painted_color(&mut runner, below_the_red_image), FRAME_COLOR);
}
