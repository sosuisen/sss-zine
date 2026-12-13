use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::exporting::{export, show_exporting};
use super::selection::frame_areas;
use super::sheet_size_dialog::{field_texts, type_into_width};
use super::sheet_view::{drop_files, label_area, plain_png, show_sheet};

const WINDOW: (f32, f32) = (1024., 768.);
const RESIZE: &str = "サイズ変更";
const CHANGE: &str = "変更";
const TITLE: &str = "台紙サイズ";

fn click_label(runner: &mut TestingRunner, text: &str) {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"))
        .center();
    runner.click_cursor((f64::from(x), f64::from(y)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn show_resize_dialog(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    click_label(&mut runner, RESIZE);
    runner
}

// 台紙の行の「背景色変更」の右に、「サイズ変更」のボタンがある。どちらもウィンドウに収まる。
#[test]
fn resize_button_is_next_to_the_background_button() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), WINDOW, (600, 400));

    let background = label_area(&runner, |text| text == "背景色変更").expect("missing the button");
    let resize = label_area(&runner, |text| text == RESIZE).expect("missing the button");

    assert_eq!(background.center().1.round(), resize.center().1.round());
    assert!(
        background.right() <= resize.left,
        "{background:?} {resize:?}"
    );
    assert!(resize.right() <= WINDOW.0, "{resize:?}");
}

// 「サイズ変更」を押すと、台紙サイズのダイアログが出る。入力欄には今の台紙のサイズが入っていて、ボタンは「変更」と「キャンセル」である。背景色の行はない。
#[test]
fn resize_button_shows_the_sheet_size_dialog_with_the_current_size() {
    let dir = TempDir::new().unwrap();

    let runner = show_resize_dialog(&dir);

    assert!(has_label(&runner, TITLE));
    assert_eq!(field_texts(&runner), ("600".into(), "400".into()));
    assert!(has_label(&runner, CHANGE));
    assert!(has_label(&runner, "キャンセル"));
    assert!(!has_label(&runner, "作成"));
    assert!(!has_label(&runner, "背景色"));
}

// サイズを打って「変更」を押すと、ダイアログが閉じ、台紙はそのサイズになる。ツールバーにも、新しいサイズが表示される。
#[test]
fn change_button_resizes_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_resize_dialog(&dir);
    type_into_width(&mut runner, "0");

    click_label(&mut runner, CHANGE);

    assert!(!has_label(&runner, TITLE));
    assert!(has_label(&runner, "6000px × 400px"));
}

// サイズを打っても、「キャンセル」を押すと、ダイアログが閉じ、台紙のサイズは変わらない。
#[test]
fn cancel_button_keeps_the_size_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_resize_dialog(&dir);
    type_into_width(&mut runner, "0");

    click_label(&mut runner, "キャンセル");

    assert!(!has_label(&runner, TITLE));
    assert!(has_label(&runner, "600px × 400px"));
}

// 台紙のサイズを変えても、オブジェクトの選択は残る。
#[test]
fn resizing_the_sheet_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    let file = plain_png(dir.path(), "sample.png", 20, [255, 0, 0]);
    drop_files(&mut runner, &[file], (100., 100.));
    assert_eq!(frame_areas(&runner).len(), 1);

    click_label(&mut runner, RESIZE);
    type_into_width(&mut runner, "0");
    click_label(&mut runner, CHANGE);

    assert_eq!(frame_areas(&runner).len(), 1);
}

// 台紙のサイズを変えた後に書き出したPNGは、新しいサイズである。
#[test]
fn exported_png_has_the_changed_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (60, 40), 1.);
    click_label(&mut runner, RESIZE);
    type_into_width(&mut runner, "0");
    click_label(&mut runner, CHANGE);

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.dimensions(), (600, 40));
}

// 「変更」を2回、描き直す前にまとめて押しても、止まらずに台紙のサイズが変わる。
#[test]
fn pressing_change_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_resize_dialog(&dir);
    type_into_width(&mut runner, "0");
    let (x, y) = label_area(&runner, |text| text == CHANGE)
        .expect("missing the change button")
        .center();
    let cursor = (f64::from(x), f64::from(y));
    runner.press_cursor(cursor);
    runner.sync_and_update();
    for _ in 0..2 {
        runner.send_event(PlatformEvent::Mouse {
            name: MouseEventName::MouseUp,
            cursor: cursor.into(),
            button: Some(MouseButton::Left),
        });
    }
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert!(has_label(&runner, "6000px × 400px"));
}
