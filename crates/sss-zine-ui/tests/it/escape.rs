use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{cancelled_dialogs, label_area, start_new_sheet};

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
