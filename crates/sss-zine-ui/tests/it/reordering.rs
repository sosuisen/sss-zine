use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{
    Area, assert_near, drop_files, label_area, plain_png, png, sheet_area, show_sheet,
    wait_for_color,
};
use super::text::{add_sample_text, items, labelled_areas};
use super::waiting::settle;

const DROP_LINE: &str = "ドロップの位置";
const THUMBNAIL: &str = "サムネイル";
const PANEL: &str = "オブジェクトパネル";
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

fn point(at: (f32, f32)) -> (f64, f64) {
    (f64::from(at.0), f64::from(at.1))
}

fn press(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.press_cursor(point(at));
}

fn move_to(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.move_cursor(point(at));
    runner.sync_and_update();
}

fn release(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.release_cursor(point(at));
    settle(runner);
}

fn item_center(runner: &TestingRunner, index: usize) -> (f32, f32) {
    let (x, y) = items(runner)[index].area.center();
    (x.round(), y.round())
}

fn item_area(runner: &TestingRunner, index: usize) -> Area {
    items(runner)[index].area
}

fn drag_item(runner: &mut TestingRunner, from: usize, to: usize) {
    let from = item_center(runner, from);
    let to = item_center(runner, to);
    press(runner, from);
    move_to(runner, to);
    release(runner, to);
}

fn names(runner: &TestingRunner) -> Vec<String> {
    items(runner).into_iter().map(|item| item.name).collect()
}

fn selected_flags(runner: &TestingRunner) -> Vec<bool> {
    items(runner).iter().map(|item| item.is_selected).collect()
}

fn drop_lines(runner: &TestingRunner) -> Vec<Area> {
    labelled_areas(runner, DROP_LINE)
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

// パネルの項目を、上にある項目の上へドラッグしてドロップすると、その項目がその位置に入る。台紙の上でも、その画像がほかの画像の上に重なる。赤、緑、青の順に重ねた後、いちばん下の赤の項目を、いちばん上の青の項目へドラッグする。
#[test]
fn item_dropped_on_an_upper_item_takes_its_place_in_the_panel_and_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let (mut runner, center) = show_three_images(&dir);
    wait_for_color(&mut runner, center, BLUE);

    drag_item(&mut runner, 2, 0);

    assert_eq!(names(&runner), ["red.png", "blue.png", "green.png"]);
    wait_for_color(&mut runner, center, RED);
}

// パネルの項目を、下にある項目の上へドラッグしてドロップすると、その項目がその位置に入る。台紙の上でも、その画像がほかの画像の下に重なる。いちばん上の青の項目を、いちばん下の赤の項目へドラッグする。
#[test]
fn item_dropped_on_a_lower_item_takes_its_place_in_the_panel_and_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let (mut runner, center) = show_three_images(&dir);

    drag_item(&mut runner, 0, 2);

    assert_eq!(names(&runner), ["green.png", "red.png", "blue.png"]);
    wait_for_color(&mut runner, center, GREEN);
}

// テキストの項目も、ドラッグで動かせる。画像、テキストの順に足した後、テキストの項目を画像の項目へドラッグすると、テキストが下になる。
#[test]
fn text_item_is_reordered_by_a_drag() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    add_sample_text(&mut runner);
    assert_eq!(names(&runner), ["テキスト", "sample.png"]);

    drag_item(&mut runner, 0, 1);

    assert_eq!(names(&runner), ["sample.png", "テキスト"]);
}

// 上の項目の上へドラッグしている間、その項目の上の辺に、ドロップの位置の線が表示される。ドロップすると、線は消える。
#[test]
fn drop_line_is_shown_at_the_top_edge_of_an_upper_item_during_the_drag() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 2);
    let to = item_center(&runner, 0);
    assert!(drop_lines(&runner).is_empty());

    press(&mut runner, from);
    move_to(&mut runner, to);

    let target = item_area(&runner, 0);
    let lines = drop_lines(&runner);
    assert_eq!(lines.len(), 1);
    assert_near(lines[0].top, target.top);
    assert_near(lines[0].left, target.left);
    assert_near(lines[0].width, target.width);
    assert_near(lines[0].height, 2.);

    release(&mut runner, to);

    assert!(drop_lines(&runner).is_empty());
}

// 下の項目の上へドラッグしている間、その項目の下の辺に、ドロップの位置の線が表示される。
#[test]
fn drop_line_is_shown_at_the_bottom_edge_of_a_lower_item_during_the_drag() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 0);
    let to = item_center(&runner, 1);

    press(&mut runner, from);
    move_to(&mut runner, to);

    let target = item_area(&runner, 1);
    let lines = drop_lines(&runner);
    assert_eq!(lines.len(), 1);
    assert_near(lines[0].bottom(), target.bottom());
    assert_near(lines[0].height, 2.);
}

// ドラッグしている項目の上と、パネルの外では、線は表示されない。
#[test]
fn drop_line_is_not_shown_over_the_dragged_item_or_outside_the_panel() {
    let dir = TempDir::new().unwrap();
    let (mut runner, center) = show_three_images(&dir);
    let from = item_center(&runner, 1);
    let upper = item_center(&runner, 0);
    let lower = item_center(&runner, 2);

    press(&mut runner, from);
    move_to(&mut runner, upper);
    assert_eq!(drop_lines(&runner).len(), 1);

    move_to(&mut runner, (from.0, from.1 + 10.));
    assert!(drop_lines(&runner).is_empty());

    move_to(&mut runner, lower);
    assert_eq!(drop_lines(&runner).len(), 1);

    move_to(&mut runner, center);
    assert!(drop_lines(&runner).is_empty());
}

// パネルの外でドロップすると、重ね順は変わらない。項目を台紙の上までドラッグして、ボタンを離す。
#[test]
fn item_dropped_outside_the_panel_keeps_the_order() {
    let dir = TempDir::new().unwrap();
    let (mut runner, center) = show_three_images(&dir);
    let from = item_center(&runner, 2);
    let over = item_center(&runner, 0);

    press(&mut runner, from);
    move_to(&mut runner, over);
    move_to(&mut runner, center);
    release(&mut runner, center);

    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
    assert!(drop_lines(&runner).is_empty());
}

// パネルの中でも、項目のない所でドロップすると、重ね順は変わらない。いちばん上の項目を、いちばん下の項目より下の空いた所までドラッグして、ボタンを離す。
#[test]
fn item_dropped_on_the_empty_part_of_the_panel_keeps_the_order() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 0);
    let over = item_center(&runner, 2);
    let last = item_area(&runner, 2);
    let panel = labelled_areas(&runner, PANEL)[0];
    let empty = (
        last.center().0.round(),
        (last.bottom() + panel.bottom()) / 2.,
    );
    assert!(empty.1 > last.bottom() + 20. && empty.1 < panel.bottom());

    press(&mut runner, from);
    move_to(&mut runner, over);
    assert_eq!(drop_lines(&runner).len(), 1);
    move_to(&mut runner, empty);
    assert!(drop_lines(&runner).is_empty());
    release(&mut runner, empty);

    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
}

// ドラッグで重ね順を変えても、選択は変わらない。青が選択されているときに、赤の項目を青の項目へドラッグすると、青が選択されたままである。
#[test]
fn drag_does_not_change_the_selection() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    assert_eq!(selected_flags(&runner), [true, false, false]);

    drag_item(&mut runner, 2, 0);

    assert_eq!(names(&runner), ["red.png", "blue.png", "green.png"]);
    assert_eq!(selected_flags(&runner), [false, true, false]);
}

// ほかの項目の上までドラッグしてから、元の項目の上へ戻ってドロップすると、重ね順も選択も変わらない。
#[test]
fn item_dropped_back_on_itself_keeps_the_order_and_the_selection() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 1);
    let lower = item_center(&runner, 2);

    press(&mut runner, from);
    move_to(&mut runner, lower);
    move_to(&mut runner, from);
    release(&mut runner, from);

    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
    assert_eq!(selected_flags(&runner), [true, false, false]);
}

// ボタンを押してから3pxだけ動かして離すと、クリックとして扱われ、その項目が選択される。
#[test]
fn press_that_moves_3px_is_a_click_that_selects_the_item() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 1);
    let to = (from.0 + 3., from.1);

    press(&mut runner, from);
    move_to(&mut runner, to);
    release(&mut runner, to);

    assert_eq!(selected_flags(&runner), [false, true, false]);
}

// ボタンを押してから4px動かすと、ドラッグが始まる。同じ項目の上で離しても、その項目は選択されない。横に4px動かしたときも、縦に4px動かしたときも、同じである。
#[test]
fn press_that_moves_4px_is_a_drag_that_does_not_select_the_item() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let middle = item_center(&runner, 1);
    let bottom = item_center(&runner, 2);

    press(&mut runner, middle);
    move_to(&mut runner, (middle.0 + 4., middle.1));
    release(&mut runner, (middle.0 + 4., middle.1));

    assert_eq!(selected_flags(&runner), [true, false, false]);

    press(&mut runner, bottom);
    move_to(&mut runner, (bottom.0, bottom.1 - 4.));
    release(&mut runner, (bottom.0, bottom.1 - 4.));

    assert_eq!(selected_flags(&runner), [true, false, false]);
}

// ドラッグが始まる前は、隣の項目の上へ動いても、線は表示されず、離しても重ね順は変わらない。項目の上の辺の1px内側で押し、2px上の隣の項目へ動かす。
#[test]
fn nothing_is_reordered_before_the_drag_starts() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let item = item_area(&runner, 1);
    let from = (item.center().0.round(), item.top.round() + 1.);
    let to = (from.0, from.1 - 2.);

    press(&mut runner, from);
    move_to(&mut runner, to);

    assert!(drop_lines(&runner).is_empty());

    release(&mut runner, to);

    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
}

// 右のボタンでは、ドラッグは始まらない。右のボタンを押して別の項目の上へ動かして離しても、重ね順は変わらない。
#[test]
fn right_button_does_not_start_a_drag_in_the_panel() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 2);
    let to = item_center(&runner, 0);

    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: point(from).into(),
        button: Some(MouseButton::Right),
    });
    runner.sync_and_update();
    move_to(&mut runner, to);
    assert!(drop_lines(&runner).is_empty());
    release(&mut runner, to);

    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
}

// 項目の左右には、8pxの余白がある。目のボタンは、左の余白のすぐ右にあり、サムネイルの60pxの枠は、目のボタンの8px右にある。線が表示されても、項目の位置と大きさは変わらない。
#[test]
fn item_keeps_its_side_margins_of_8px_and_its_area_while_the_drop_line_is_shown() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let before = item_area(&runner, 0);
    let thumbnail = labelled_areas(&runner, THUMBNAIL)
        .into_iter()
        .min_by(|a, b| a.top.total_cmp(&b.top))
        .unwrap();
    let delete = labelled_areas(&runner, "削除")
        .into_iter()
        .min_by(|a, b| a.top.total_cmp(&b.top))
        .unwrap();
    let eye = labelled_areas(&runner, "非表示にする")
        .into_iter()
        .min_by(|a, b| a.top.total_cmp(&b.top))
        .unwrap();
    assert_near(eye.left - before.left, 8.);
    assert_near(thumbnail.center().0 - eye.right(), 8. + 30.);
    assert_near(before.right() - delete.right(), 8.);
    let from = item_center(&runner, 2);
    let to = item_center(&runner, 0);

    press(&mut runner, from);
    move_to(&mut runner, to);

    assert_eq!(drop_lines(&runner).len(), 1);
    let after = item_area(&runner, 0);
    assert_near(after.top, before.top);
    assert_near(after.height, before.height);
}

// 項目を、パネルの一番下の台紙の行の上へドラッグしてドロップしても、重ね順は変わらない。台紙の行より下には、何も入らない。ドロップの位置の線も、表示されない。
#[test]
fn item_dropped_on_the_sheet_row_keeps_the_order() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 0);
    let to = label_area(&runner, |text| text == "台紙")
        .expect("missing the sheet row")
        .center();

    press(&mut runner, from);
    move_to(&mut runner, to);
    assert!(drop_lines(&runner).is_empty());
    release(&mut runner, to);

    assert_eq!(names(&runner), ["blue.png", "green.png", "red.png"]);
}

// 項目の間のセパレーターの上は、そのすぐ下の項目の上と同じに扱う。ドロップの位置の線が出て、離すと、すぐ下の項目の位置に入る。いちばん下の赤の項目を、青と緑の間のセパレーターまでドラッグする。
#[test]
fn item_dropped_on_a_separator_takes_the_place_of_the_item_below_it() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_three_images(&dir);
    let from = item_center(&runner, 2);
    let separator = labelled_areas(&runner, "区切り")
        .into_iter()
        .min_by(|a, b| a.top.total_cmp(&b.top))
        .unwrap();
    let on_separator = (from.0, separator.top + separator.height / 2.);

    let over_green = item_center(&runner, 1);

    press(&mut runner, from);
    move_to(&mut runner, over_green);
    move_to(&mut runner, on_separator);

    assert_eq!(drop_lines(&runner).len(), 1);
    release(&mut runner, on_separator);
    assert_eq!(names(&runner), ["blue.png", "red.png", "green.png"]);
}
