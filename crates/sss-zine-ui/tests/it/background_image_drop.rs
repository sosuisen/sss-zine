use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{drop_files, label_area, painted_color, plain_png, sheet_area, show_sheet};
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

fn row_point(runner: &TestingRunner) -> (f32, f32) {
    label_area(runner, |label| label == ROW)
        .expect("missing the row of the sheet")
        .center()
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

// オブジェクトパネルの台紙の行に画像ファイルを1枚ドロップすると、そのファイルの名前と、3つの置き方と「キャンセル」のある、背景画像の置き方のダイアログが出る。ドロップしただけでは、台紙は変わらない。
#[test]
fn image_dropped_on_the_sheet_row_shows_the_placements() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    let row = row_point(&runner);

    drop_files(&mut runner, &[file], row);
    settle(&mut runner);

    for text in [TITLE, "sample.png", ACTUAL, FIT, SHEET_TO_IMAGE, CANCEL] {
        assert!(has_label(&runner, text), "{text}");
    }
    let center = sheet_area(&runner).center();
    assert_eq!(painted_color(&mut runner, center), WHITE);
}
