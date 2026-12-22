use std::{fs, path::PathBuf};

use freya_testing::prelude::*;
use image::{ImageFormat, Rgb, RgbImage};
use tempfile::TempDir;

use super::background_image::click_label;
use super::saving::FakeDialog;
use super::sheet_size_dialog::send_in_one_batch;
use super::sheet_view::{
    drop_files, image_areas, label_area, painted_color, plain_png, sheet_area, show_sheet,
    show_sheet_with_dialogs,
};
use super::text::items;
use super::waiting::{settle, wait_until};

const WINDOW: (f32, f32) = (1024., 768.);
const SHEET: (u32, u32) = (600, 400);
const ROW: &str = "台紙";
const TITLE: &str = "背景画像の置き方";
const ACTUAL: &str = "等倍で置く";
const FIT: &str = "フィット";
const SHEET_TO_IMAGE: &str = "台紙を画像に合わせる";
const CANCEL: &str = "キャンセル";
const SETTINGS: &str = "設定";
const SETTINGS_TITLE: &str = "台紙の設定";
const SELECT: &str = "選択";
const FAILED: &str = "背景画像のファイルを読めませんでした。";
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];

fn row_point(runner: &TestingRunner) -> (f32, f32) {
    label_area(runner, |label| label == ROW)
        .expect("missing the row of the sheet")
        .center()
}

pub(super) fn drop_on_the_row(runner: &mut TestingRunner, files: &[PathBuf]) {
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

// 形式は、拡張子ではなく、ファイルの中身で決まる。名前が「.dat」で終わるJPEGのファイルを台紙の行にドロップしても、置き方のダイアログが出る。
#[test]
fn format_of_a_file_dropped_on_the_sheet_row_is_decided_by_its_content() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let file = dir.path().join("sample.dat");
    RgbImage::from_pixel(40, 30, Rgb(RED))
        .save_with_format(&file, ImageFormat::Jpeg)
        .unwrap();

    drop_on_the_row(&mut runner, &[file]);

    assert!(has_label(&runner, TITLE));
    assert!(has_label(&runner, "sample.dat"));
}

// 台紙の行にドロップした後に「フィット」を選ぶと、ダイアログが閉じ、その画像が台紙の背景画像になる。100px四方の画像は、600px×400pxの台紙の高さいっぱいの大きさで描かれる。画像オブジェクトは増えない。
#[test]
fn placement_chosen_after_a_drop_on_the_sheet_row_sets_the_background_image() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    drop_on_the_row(&mut runner, &[file]);

    click_label(&mut runner, FIT);

    assert!(!has_label(&runner, TITLE));
    let sheet = sheet_area(&runner);
    let middle = sheet.center().1;
    assert_eq!(painted_color(&mut runner, (sheet.left + 150., middle)), RED);
    assert_eq!(
        painted_color(&mut runner, (sheet.left + 50., middle)),
        WHITE
    );
    assert_eq!(items(&runner).len(), 0);
}

// 置ける形式（PNG、JPEG、BMP、GIF、WebP）でないファイル、読めないファイル、複数のファイルは、台紙の行にドロップしても何も起きない。置き方のダイアログは出ず、画像オブジェクトも増えず、背景は前のままである。後で台紙の設定のダイアログを開いても、ファイルを読めなかったという表示は出ない。
#[test]
fn files_that_are_not_accepted_on_the_sheet_row_do_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let text = dir.path().join("sample.txt");
    fs::write(&text, "sample").unwrap();
    let missing = dir.path().join("missing.png");
    let first = plain_png(dir.path(), "first.png", 100, RED);
    let second = plain_png(dir.path(), "second.png", 100, GREEN);

    for files in [vec![text], vec![missing], vec![first, second]] {
        drop_on_the_row(&mut runner, &files);

        assert!(!has_label(&runner, TITLE), "{files:?}");
    }

    assert_eq!(items(&runner).len(), 0);
    assert_eq!(sheet_center_color(&mut runner), WHITE);
    click_label(&mut runner, SETTINGS);
    assert!(has_label(&runner, SETTINGS_TITLE));
    assert!(!has_label(&runner, FAILED));
}

// 台紙の設定のダイアログが出ている間は、台紙の行はダイアログの下にあり、ドロップは行に届かない。その位置に画像ファイルをドロップしても、置き方のダイアログは出ず、画像オブジェクトも増えない。
#[test]
fn drop_at_the_sheet_row_under_the_settings_dialog_does_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    click_label(&mut runner, SETTINGS);

    drop_on_the_row(&mut runner, &[file]);

    assert!(has_label(&runner, SETTINGS_TITLE));
    assert!(!has_label(&runner, TITLE));
    assert_eq!(items(&runner).len(), 0);
}

// 置き方のダイアログが出ている間は、台紙の行はダイアログの下にあり、ドロップは行に届かない。その位置に別の画像ファイルをドロップしても、止まらず、ダイアログは前のファイルのままで、画像オブジェクトも増えない。
#[test]
fn drop_at_the_sheet_row_under_the_placement_dialog_keeps_the_waiting_file() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let first = plain_png(dir.path(), "first.png", 100, RED);
    let second = plain_png(dir.path(), "second.png", 100, GREEN);
    drop_on_the_row(&mut runner, &[first]);

    drop_on_the_row(&mut runner, &[second]);

    assert!(has_label(&runner, TITLE));
    assert!(has_label(&runner, "first.png"));
    assert_eq!(items(&runner).len(), 0);
}

// 「選択」のファイルのダイアログの答えを待つ間は、台紙の行は台紙の設定のダイアログの下にあり、ドロップは行に届かない。その位置に画像ファイルをドロップしても、止まらず、置き方のダイアログは出ない。答えが届くと、選んだファイルの置き方のダイアログが出る。
#[test]
fn drop_at_the_sheet_row_while_the_file_dialog_is_open_shows_no_placements() {
    let dir = TempDir::new().unwrap();
    let chosen = plain_png(dir.path(), "chosen.png", 100, RED);
    let dropped = plain_png(dir.path(), "dropped.png", 100, GREEN);
    let dialog = FakeDialog::choosing_background(chosen);
    dialog.hold_background(true);
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, SHEET, 1., dialog.dialogs());
    click_label(&mut runner, SETTINGS);
    click_label(&mut runner, SELECT);

    drop_on_the_row(&mut runner, &[dropped]);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(dialog.background_asked(), 1);
    dialog.hold_background(false);
    wait_until(&mut runner, "the chosen picture", |runner| {
        has_label(runner, TITLE)
    });
    assert!(has_label(&runner, "chosen.png"));
}
