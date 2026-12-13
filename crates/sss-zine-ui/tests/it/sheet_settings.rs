use std::time::Duration;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_size_dialog::{Field, fields};
use super::sheet_view::{Area, area_of, label_area, painted_color, sheet_area, show_sheet};

const WINDOW: (f32, f32) = (1024., 768.);
const SETTINGS: &str = "設定";
const TITLE: &str = "台紙の設定";
const CLOSE: &str = "閉じる";
const PICKER: &str = "背景色の選択";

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

fn picker_area(runner: &TestingRunner) -> Option<Area> {
    runner.find(|node, element| {
        (element.accessibility().builder.label() == Some(PICKER)).then(|| area_of(&node))
    })
}

fn dialog_fields(runner: &TestingRunner) -> Vec<Field> {
    let mut fields = fields(runner);
    fields.split_off(fields.len() - 2)
}

fn dialog_field_texts(runner: &TestingRunner) -> Vec<String> {
    dialog_fields(runner)
        .into_iter()
        .map(|field| field.text)
        .collect()
}

fn click(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.click_cursor((f64::from(at.0), f64::from(at.1)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(400));
}

fn pick_black(runner: &mut TestingRunner) {
    let picker = picker_area(runner).expect("missing the color picker");
    click(runner, (picker.left + 20., picker.top + 12.));
    let swatch_right = picker.left + 40.;
    click(runner, (swatch_right + 12., picker.top + 8. + 137.));
}

fn sheet_color(runner: &mut TestingRunner) -> [u8; 3] {
    let sheet = sheet_area(runner);
    painted_color(runner, (sheet.left + 4., sheet.top + 4.))
}

fn is_dark(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel < 40)
}

fn type_into_the_dialog_width(runner: &mut TestingRunner, text: &str) {
    runner.click_cursor(dialog_fields(runner)[0].center);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    runner.write_text(text);
    runner.sync_and_update();
}

fn show_settings(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    click_label(&mut runner, SETTINGS);
    runner
}

// 「設定」を押すと、台紙の設定のダイアログが出る。背景色の欄と、今のサイズが入った横と縦の欄と、「閉じる」のボタンがあり、「キャンセル」はない。
#[test]
fn settings_button_shows_the_dialog_with_the_current_values() {
    let dir = TempDir::new().unwrap();

    let runner = show_settings(&dir);

    assert!(has_label(&runner, TITLE));
    assert!(has_label(&runner, "背景色"));
    assert!(picker_area(&runner).is_some());
    assert_eq!(dialog_field_texts(&runner), ["600", "400"]);
    assert!(has_label(&runner, CLOSE));
    assert!(!has_label(&runner, "キャンセル"));
}

// 色を選ぶ部品で色を選ぶと、ダイアログを開いたまま、台紙がその色になる。
#[test]
fn picked_color_paints_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    pick_black(&mut runner);

    assert!(has_label(&runner, CLOSE));
    let color = sheet_color(&mut runner);
    assert!(is_dark(color), "{color:?}");
}

// メニューで規定値を選ぶと、ダイアログを開いたまま、台紙がそのサイズになる。
#[test]
fn chosen_preset_resizes_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    click_label(&mut runner, "ユーザー指定値");
    click_label(&mut runner, "1:1 - 1000x1000");

    assert!(has_label(&runner, CLOSE));
    assert!(has_label(&runner, "1000px × 1000px"));
}

// 横の欄に打ってEnterを押すと、ダイアログを開いたまま、台紙がそのサイズになる。
#[test]
fn enter_in_a_field_resizes_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_into_the_dialog_width(&mut runner, "0");

    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();

    assert!(has_label(&runner, CLOSE));
    assert!(has_label(&runner, "6000px × 400px"));
}

// 横の欄に打ってから縦の欄を押すと、横の欄からフォーカスが外れ、ダイアログを開いたまま、台紙がそのサイズになる。
#[test]
fn leaving_a_field_resizes_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_into_the_dialog_width(&mut runner, "0");
    assert!(has_label(&runner, "600px × 400px"));

    runner.click_cursor(dialog_fields(&runner)[1].center);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert!(has_label(&runner, CLOSE));
    assert!(has_label(&runner, "6000px × 400px"));
}
