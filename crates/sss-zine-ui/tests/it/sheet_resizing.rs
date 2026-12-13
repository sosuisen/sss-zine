use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::exporting::{export, show_exporting};
use super::selection::frame_areas;
use super::sheet_size_dialog::{
    Field, backspaces, field_texts, fields, focus_width, mouse_at, press_down, send_in_one_batch,
    type_into_width,
};
use super::sheet_view::{drop_files, label_area, plain_png, show_sheet};
use super::text::{add_sample_text, items};
use super::typing::type_characters;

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

fn dialog_fields(runner: &TestingRunner) -> Vec<Field> {
    let mut fields = fields(runner);
    fields.split_off(fields.len() - 2)
}

fn type_into_the_dialog_width(runner: &mut TestingRunner, text: &str) {
    runner.click_cursor(dialog_fields(runner)[0].center);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    runner.write_text(text);
    runner.sync_and_update();
}

fn text_of_the_only_item(runner: &TestingRunner) -> String {
    let items = items(runner);
    assert_eq!(items.len(), 1);
    items[0].name.clone()
}

// テキストオブジェクトを選んだまま「サイズ変更」を押し、幅の欄に数字を打つと、欄に入る。テキストオブジェクトの文字は変わらない。
#[test]
fn width_field_takes_the_typing_while_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, RESIZE);

    type_into_the_dialog_width(&mut runner, "0");

    let texts: Vec<_> = dialog_fields(&runner)
        .into_iter()
        .map(|field| field.text)
        .collect();
    assert_eq!(texts, ["6000", "400"]);
    assert_eq!(text_of_the_only_item(&runner), text);
}

// サイズのダイアログを閉じると、選択されているテキストオブジェクトに、また文字を打てる。
#[test]
fn selected_text_object_takes_the_typing_again_after_the_dialog_closes() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, RESIZE);
    type_into_the_dialog_width(&mut runner, "0");

    click_label(&mut runner, "キャンセル");
    type_characters(&mut runner, "x");

    assert_eq!(text_of_the_only_item(&runner), format!("{text}x"));
}

// 幅の欄を空にする打鍵と「変更」の押下が、描き直す前にまとめて届いても、止まらない。押下は捨てられ、台紙のサイズは変わらない。
#[test]
fn change_press_in_the_same_batch_as_emptying_a_field_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_resize_dialog(&dir);
    focus_width(&mut runner);
    press_down(&mut runner, CHANGE);
    let mut events = backspaces(4);
    events.push(mouse_at(&runner, MouseEventName::MouseUp, CHANGE));

    send_in_one_batch(&mut runner, events);

    assert!(has_label(&runner, "600px × 400px"));
}

// テキストオブジェクトを選んだまま「背景色変更」を押し、文字を打っても、テキストオブジェクトの文字は変わらない。
#[test]
fn background_dialog_keeps_the_typing_from_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, "背景色変更");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    type_characters(&mut runner, "x");

    assert_eq!(text_of_the_only_item(&runner), text);
}

// 台紙サイズのダイアログを開いてすぐに文字を打っても、選択されているテキストオブジェクトの文字は変わらない。
#[test]
fn resize_dialog_keeps_the_typing_from_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, RESIZE);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    type_characters(&mut runner, "x");

    assert_eq!(text_of_the_only_item(&runner), text);
}
