use freya_testing::prelude::*;
use tempfile::TempDir;

use super::saving::{FakeDialog, file_names, press_save, says_that_the_save_failed, show};
use super::sheet_view::{Area, label_area, sheet_area, start_with_dialogs};
use super::text::click;

const EXPORT: &str = "書き出す";
const OPEN: &str = "開く";
const EXPORT_FAILED: &str = "書き出せませんでした。";

fn area(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |label| label == text).unwrap_or_else(|| panic!("missing label: {text}"))
}

fn press_export(runner: &mut TestingRunner) {
    let button = area(runner, EXPORT);
    click(runner, button.center());
    runner.sync_and_update();
    runner.sync_and_update();
}

fn says_that_the_export_failed(runner: &TestingRunner) -> bool {
    label_area(runner, |text| text == EXPORT_FAILED).is_some()
}

// ツールバーの「開く」のボタンの右に、「書き出す」のボタンがある。台紙のサイズの表示は、その右にある。ボタンは、台紙より上にある。
#[test]
fn export_button_is_right_of_the_open_button_in_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    let open = area(&runner, OPEN);
    let export = area(&runner, EXPORT);
    let size = area(&runner, "600px × 400px");
    let sheet = sheet_area(&runner);

    assert!(open.right() <= export.left, "{open:?} {export:?}");
    assert!(export.right() <= size.left, "{export:?} {size:?}");
    assert!(export.bottom() <= sheet.top, "{export:?} {sheet:?}");
}

// 台紙が作られる前の、台紙サイズのダイアログには、「書き出す」のボタンはない。
#[test]
fn export_button_is_not_shown_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let dialogs = FakeDialog::default().dialogs();
    let mut runner = start_with_dialogs(dir.path(), (1024., 768.), 1., dialogs);
    runner.sync_and_update();

    assert!(label_area(&runner, |text| text == EXPORT).is_none());
}

// 「書き出す」を押すと、書き出す場所を尋ねるダイアログが、「無題.png」を既定のファイル名にして出る。押す前は、出ない。押すたびに出る。保存する場所を尋ねるダイアログと、開くファイルを尋ねるダイアログは、出ない。
#[test]
fn pressing_export_shows_the_export_dialog_every_time() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    assert_eq!(dialog.export_asked(), [""; 0]);

    press_export(&mut runner);
    assert_eq!(dialog.export_asked(), ["無題.png"]);

    press_export(&mut runner);
    assert_eq!(dialog.export_asked(), ["無題.png", "無題.png"]);
    assert_eq!(dialog.asked(), [""; 0]);
    assert_eq!(dialog.open_asked(), 0);
}

// 書き出しのダイアログを取り消すと、ファイルは書かれず、画面には、何も表示されない。ダイアログは1回出て、画面は、その取り消しの答えを受け取っている。
#[test]
fn cancelled_dialog_exports_nothing() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);

    press_export(&mut runner);

    assert_eq!(dialog.export_asked().len(), 1);
    assert_eq!(dialog.answers_taken(), 1);
    assert_eq!(file_names(&dir), ["settings.json"]);
    assert!(!says_that_the_export_failed(&runner));
}

// 「保存できませんでした」の表示は、「書き出す」を押すと消える。書き出しのダイアログを取り消しても、戻らない。
#[test]
fn save_failure_message_goes_away_when_export_is_pressed() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    assert!(says_that_the_save_failed(&runner));

    press_export(&mut runner);

    assert!(!says_that_the_save_failed(&runner));
}
