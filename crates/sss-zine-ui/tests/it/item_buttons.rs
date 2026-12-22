use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::object_panel::panel_area;
use super::sheet_view::{Area, area_of, show_sheet};
use super::text::{click, items, press_add_text};
use super::waiting::settle;

const DELETE: &str = "削除";

fn buttons_named(runner: &TestingRunner, name: &str) -> Vec<Area> {
    let mut buttons: Vec<Area> = runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Button
            && accessibility.builder.label() == Some(name))
        .then(|| area_of(&node))
    });
    buttons.sort_by(|a, b| a.top.total_cmp(&b.top));
    buttons
}

pub(super) fn item_list(runner: &TestingRunner) -> Area {
    let panel = panel_area(runner);
    runner
        .find_many(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::ScrollView)
                .then(|| area_of(&node))
        })
        .into_iter()
        .filter(|area: &Area| panel.contains((area.left, area.top)))
        .max_by(|a, b| a.height.total_cmp(&b.height))
        .expect("missing the list of the items")
}

fn show_texts(dir: &TempDir, count: usize) -> TestingRunner {
    show_texts_in(dir, 768., count)
}

fn show_texts_in(dir: &TempDir, window_height: f32, count: usize) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., window_height), (600, 400));
    for _ in 0..count {
        press_add_text(&mut runner);
    }
    assert_eq!(items(&runner).len(), count);
    runner
}

pub(super) fn show_overflowing_list(dir: &TempDir) -> TestingRunner {
    let runner = show_texts(dir, 20);
    let list = item_list(&runner);
    let last = items(&runner).last().unwrap().area;
    assert!(last.bottom() > list.bottom(), "{last:?} {list:?}");
    runner
}

fn right_end_inside(button: Area) -> (f32, f32) {
    (button.right() - 1.5, button.center().1)
}

fn move_there(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.move_cursor((f64::from(at.0), f64::from(at.1)));
    runner.sync_and_update();
}

fn click_after_moving_there(runner: &mut TestingRunner, at: (f32, f32)) {
    move_there(runner, at);
    click(runner, at);
}

// 一覧があふれているときも、項目の「削除」のボタンの右端の内側へマウスを動かして押すと、その項目が消える。
#[test]
fn right_end_of_the_delete_button_removes_the_item_while_the_list_overflows() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_overflowing_list(&dir);
    let delete = buttons_named(&runner, DELETE)[0];

    click_after_moving_there(&mut runner, right_end_inside(delete));

    assert_eq!(items(&runner).len(), 19);
}

// 一覧があふれているとき、スクロールバーのつまみをつかんで下へ動かすと、一覧が上へ送られる。
#[test]
fn dragging_the_scroll_thumb_down_scrolls_the_list_while_it_overflows() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_overflowing_list(&dir);
    let list = item_list(&runner);
    let first = items(&runner)[0].area;
    let from = (f64::from(list.right() - 4.), f64::from(list.top + 6.));
    let to = (from.0, f64::from(list.center().1));

    move_there(&mut runner, (from.0 as f32, from.1 as f32));
    runner.press_cursor(from);
    runner.move_cursor(to);
    runner.sync_and_update();
    runner.release_cursor(to);
    settle(&mut runner);

    let moved = items(&runner)[0].area;
    assert!(moved.top < first.top, "{moved:?} {first:?}");
}

// 一覧があふれていないとき、項目の行は、一覧の幅いっぱいである。
#[test]
fn items_fill_the_width_of_the_list_while_it_does_not_overflow() {
    let dir = TempDir::new().unwrap();
    let runner = show_texts(&dir, 2);
    let list = item_list(&runner);

    for item in items(&runner) {
        assert!(
            (item.area.right() - list.right()).abs() < 0.5,
            "{:?} {list:?}",
            item.area
        );
    }
}

fn content_height(runner: &TestingRunner) -> f32 {
    let items = items(runner);
    items.last().unwrap().area.bottom() - items[0].area.top
}

// The layout rounds the heights, so at some window heights the list misses the height of its
// items by the smallest step of a number. This tries several numbers of items until the two
// heights are the same.
fn show_texts_that_just_fit() -> (TempDir, TestingRunner) {
    for count in 6..=14 {
        let probe_dir = TempDir::new().unwrap();
        let probe = show_texts(&probe_dir, count);
        let shortage = item_list(&probe).height - content_height(&probe);
        drop(probe);
        let dir = TempDir::new().unwrap();
        let runner = show_texts_in(&dir, 768. - shortage, count);
        if item_list(&runner).height == content_height(&runner) {
            return (dir, runner);
        }
    }
    panic!("no window height makes the list as high as its items");
}

// 項目の高さの合計が、一覧の高さとちょうど同じときは、あふれていないので、項目の行は一覧の幅いっぱいである。
#[test]
fn items_fill_the_width_of_the_list_while_they_just_fit_in_it() {
    let (_dir, runner) = show_texts_that_just_fit();

    let list = item_list(&runner);
    assert_eq!(content_height(&runner), list.height);
    for item in items(&runner) {
        assert!(
            (item.area.right() - list.right()).abs() < 0.5,
            "{:?} {list:?}",
            item.area
        );
    }
}
