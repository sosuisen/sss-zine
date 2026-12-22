use std::path::Path;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::background_image::click_label;
use super::format_dialog::{choice, press_choice};
use super::language::{in_each_language, tr};
use super::sheet_view::{
    Area, NEW_SHEET, drop_files, has_sheet_size, label_area, plain_png, start,
};
use super::waiting::settle;

const TITLE: &str = "sss-zine";
const OPEN_SAVED: &str = "保存したファイルを開く";
const AT_STARTUP: &str = "起動時にこの開始画面を開く";
const ROW: f32 = 20.;
const WINDOW: (f32, f32) = (1024., 768.);
const DIALOG_WIDTH: f32 = 360.;

fn launch(settings_dir: &Path) -> TestingRunner {
    let mut runner = start(settings_dir, WINDOW, 1.);
    runner.sync_and_update();
    runner
}

fn area(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |label| label == text).unwrap_or_else(|| panic!("missing label: {text}"))
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

// 起動すると、スタートアップダイアログが出る。ボタンは「新規作成」と「保存したファイルを開く」の2つである。台紙サイズのダイアログと台紙は、まだ表示されない。
#[test]
fn start_up_dialog_is_shown_at_launch() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    assert!(has_label(&runner, NEW_SHEET));
    assert!(has_label(&runner, OPEN_SAVED));
    assert!(!has_label(&runner, "台紙サイズ"));
    assert!(!has_label(&runner, "作成"));
    assert!(!has_label(&runner, "開く"));
    assert!(!has_sheet_size(&runner, 1192, 1684));
}

// スタートアップダイアログでは、見出しの「sss-zine」の下に「新規作成」があり、その下に「保存したファイルを開く」がある。その下に、1段あけて、「起動時にこの開始画面を開く」のチェックボックスがある。どれも、画面の中央の幅360pxのダイアログの中にある。日本語でも英語でも同じである。
#[test]
fn start_up_dialog_lists_the_title_the_buttons_and_the_check_box_from_the_top_in_each_language() {
    in_each_language(check_the_start_up_dialog);
}

fn check_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    let title = area(&runner, TITLE);
    let new_sheet = area(&runner, tr(NEW_SHEET, "New"));
    let open = area(&runner, tr(OPEN_SAVED, "Open a saved file"));
    assert!(title.bottom() <= new_sheet.top, "{title:?} {new_sheet:?}");
    assert!(new_sheet.bottom() <= open.top, "{new_sheet:?} {open:?}");
    let at_startup = choice(&runner, tr(AT_STARTUP, "Show this start screen at startup"))
        .expect("missing the check box")
        .area;
    assert!(
        open.bottom() + ROW <= at_startup.top,
        "{open:?} {at_startup:?}"
    );
    let left = (WINDOW.0 - DIALOG_WIDTH) / 2.;
    for item in [title, new_sheet, open, at_startup] {
        assert!(item.left >= left, "{item:?}");
        assert!(item.right() <= left + DIALOG_WIDTH, "{item:?}");
        assert!(item.top >= 0. && item.bottom() <= WINDOW.1, "{item:?}");
    }
}

fn is_checked(runner: &TestingRunner) -> bool {
    choice(runner, AT_STARTUP)
        .expect("missing the check box")
        .is_selected
}

// 初めての起動では、「起動時にこの開始画面を開く」にチェックが付いている。外しても、スタートアップダイアログは閉じない。外したことは、設定のファイルにすぐに書かれ、次の起動では、スタートアップダイアログが出ない。
#[test]
fn unchecked_start_up_dialog_stays_and_is_not_shown_at_the_next_launch() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    assert!(is_checked(&runner));

    press_choice(&mut runner, AT_STARTUP);

    assert!(!is_checked(&runner));
    assert!(has_label(&runner, OPEN_SAVED));
    let next = launch(dir.path());
    assert!(!has_label(&next, OPEN_SAVED));
    assert!(!has_label(&next, AT_STARTUP));
}

// チェックを外してからもう一度付けると、次の起動でも、スタートアップダイアログが出る。
#[test]
fn start_up_dialog_checked_again_is_shown_at_the_next_launch() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    press_choice(&mut runner, AT_STARTUP);
    press_choice(&mut runner, AT_STARTUP);

    assert!(is_checked(&runner));
    assert!(has_label(&launch(dir.path()), OPEN_SAVED));
}

// チェックを外した後に台紙サイズのダイアログを取り消すと、その起動の間は、スタートアップダイアログに戻る。
#[test]
fn cancelled_new_sheet_returns_to_the_unchecked_start_up_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    press_choice(&mut runner, AT_STARTUP);

    click_label(&mut runner, NEW_SHEET);
    click_label(&mut runner, "キャンセル");

    assert!(has_label(&runner, OPEN_SAVED));
    assert!(!is_checked(&runner));
}

// スタートアップダイアログが出ている間に画像ファイルをドロップしても、何も起きない。ダイアログは残り、台紙はできない。
#[test]
fn image_dropped_on_the_start_up_dialog_does_nothing() {
    let dir = TempDir::new().unwrap();
    let file = plain_png(dir.path(), "sample.png", 100, [255, 0, 0]);
    let mut runner = launch(dir.path());

    drop_files(&mut runner, &[file], (WINDOW.0 / 2., WINDOW.1 / 2.));
    settle(&mut runner);

    assert!(has_label(&runner, OPEN_SAVED));
    assert!(!has_sheet_size(&runner, 100, 100));
}
