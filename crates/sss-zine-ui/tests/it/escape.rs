use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_settings::show_settings;
use super::sheet_size_dialog::{mouse_at, press_down, send_in_one_batch};
use super::sheet_view::{cancelled_dialogs, label_area, show_sheet, start_new_sheet};
use super::text::{add_sample_text, items};

const SETTINGS: &str = "設定";
const SETTINGS_TITLE: &str = "台紙の設定";
const CLOSE: &str = "閉じる";
const DIALOG_TITLE: &str = "台紙サイズ";
const NEW_SHEET: &str = "新規作成";

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn press_escape(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();
}

fn show_size_dialog_at_start(dir: &TempDir) -> TestingRunner {
    start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs())
}

// 起動のときの台紙サイズのダイアログでEscを押すと、ダイアログが閉じ、スタートアップダイアログに戻る。
#[test]
fn escape_in_the_size_dialog_at_start_goes_back_to_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);

    press_escape(&mut runner);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_label(&runner, NEW_SHEET));
}

fn escape_down() -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Escape),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    }
}

// 台紙の設定のダイアログでEscを押すと、ダイアログが閉じる。
#[test]
fn escape_closes_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    press_escape(&mut runner);

    assert!(!has_label(&runner, SETTINGS_TITLE));
}

// テキストオブジェクトを選んだまま台紙の設定のダイアログでEscを押すと、ダイアログが閉じる。テキストオブジェクトの文字は変わらない。
#[test]
fn escape_under_the_settings_dialog_does_not_reach_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let before = items(&runner)
        .into_iter()
        .map(|item| item.name)
        .collect::<Vec<_>>();
    let button = label_area(&runner, |label| label == SETTINGS).expect("missing the button");
    runner.click_cursor((f64::from(button.center().0), f64::from(button.center().1)));
    runner.sync_and_update();

    press_escape(&mut runner);

    assert!(!has_label(&runner, SETTINGS_TITLE));
    let after = items(&runner)
        .into_iter()
        .map(|item| item.name)
        .collect::<Vec<_>>();
    assert_eq!(after, before);
}

// Escを2回、描き直す前にまとめて押しても、止まらずに台紙の設定のダイアログが閉じる。
#[test]
fn escape_twice_in_one_batch_closes_the_settings_dialog_without_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    send_in_one_batch(&mut runner, vec![escape_down(), escape_down()]);

    assert!(!has_label(&runner, SETTINGS_TITLE));
}

// Escと「閉じる」の押下が、描き直す前にまとめて届いても、止まらずに台紙の設定のダイアログが閉じる。
#[test]
fn escape_in_the_same_batch_as_close_closes_the_settings_dialog_without_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    press_down(&mut runner, CLOSE);
    let events = vec![
        escape_down(),
        mouse_at(&runner, MouseEventName::MouseUp, CLOSE),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, SETTINGS_TITLE));
}
