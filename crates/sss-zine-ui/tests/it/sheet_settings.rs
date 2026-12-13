use std::time::Duration;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_size_dialog::{Field, fields};
use super::sheet_view::{Area, area_of, label_area, show_sheet};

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
