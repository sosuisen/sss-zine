use std::path::PathBuf;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::background_image::click_label;
use super::sheet_size_dialog::send_in_one_batch;
use super::sheet_view::{
    drop_files, image_areas, label_area, painted_color, plain_png, sheet_area, show_sheet,
};
use super::text::items;
use super::waiting::settle;

const WINDOW: (f32, f32) = (1024., 768.);
const SHEET: (u32, u32) = (600, 400);
const ROW: &str = "台紙";
const TITLE: &str = "背景画像の置き方";
const ACTUAL: &str = "等倍で置く";
const FIT: &str = "フィット";
const SHEET_TO_IMAGE: &str = "台紙を画像に合わせる";
const CANCEL: &str = "キャンセル";
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];

fn row_point(runner: &TestingRunner) -> (f32, f32) {
    label_area(runner, |label| label == ROW)
        .expect("missing the row of the sheet")
        .center()
}

fn drop_on_the_row(runner: &mut TestingRunner, files: &[PathBuf]) {
    let row = row_point(runner);
    drop_files(runner, files, row);
    settle(runner);
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn sheet_center_color(runner: &mut TestingRunner) -> [u8; 3] {
    let center = sheet_area(runner).center();
    painted_color(runner, center)
}

// オブジェクトパネルの台紙の行に画像ファイルを1枚ドロップすると、そのファイルの名前と、3つの置き方と「キャンセル」のある、背景画像の置き方のダイアログが出る。
#[test]
fn image_dropped_on_the_sheet_row_shows_the_placements() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let file = plain_png(dir.path(), "sample.png", 100, RED);

    drop_on_the_row(&mut runner, &[file]);

    for text in [TITLE, "sample.png", ACTUAL, FIT, SHEET_TO_IMAGE, CANCEL] {
        assert!(has_label(&runner, text), "{text}");
    }
}

// 台紙の行にドロップした画像は、画像オブジェクトにならない。置き方のダイアログの「キャンセル」を押すと、ダイアログが閉じ、台紙は前のままである。
#[test]
fn image_dropped_on_the_sheet_row_is_not_added_as_an_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let file = plain_png(dir.path(), "sample.png", 100, RED);

    drop_on_the_row(&mut runner, &[file]);
    click_label(&mut runner, CANCEL);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(items(&runner).len(), 0);
    assert!(image_areas(&runner).is_empty());
    assert_eq!(sheet_center_color(&mut runner), WHITE);
}

// 台紙の行へのドロップが、描き直す前に2回まとめて届いても、止まらない。2回目は捨てられ、置き方のダイアログは、1回目のファイルのものである。
#[test]
fn dropping_twice_before_a_redraw_keeps_the_first_file() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let first = plain_png(dir.path(), "first.png", 100, RED);
    let second = plain_png(dir.path(), "second.png", 100, GREEN);
    let row = row_point(&runner);
    let drops = [first, second]
        .into_iter()
        .map(|file| PlatformEvent::File {
            name: FileEventName::FileDrop,
            cursor: (f64::from(row.0), f64::from(row.1)).into(),
            file_paths: vec![file],
        })
        .collect();

    send_in_one_batch(&mut runner, drops);

    assert!(has_label(&runner, "first.png"));
    assert!(!has_label(&runner, "second.png"));
}
