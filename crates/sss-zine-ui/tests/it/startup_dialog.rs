use std::path::Path;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::language::{in_each_language, tr};
use super::sheet_view::has_sheet_size;
use super::sheet_view::{Area, NEW_SHEET, label_area, start};

const TITLE: &str = "sss-zine";
const OPEN_SAVED: &str = "保存したファイルを開く";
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

// スタートアップダイアログでは、見出しの「sss-zine」の下に「新規作成」があり、その下に「保存したファイルを開く」がある。どれも、画面の中央の幅360pxのダイアログの中にある。日本語でも英語でも同じである。
#[test]
fn start_up_dialog_lists_the_title_and_the_two_buttons_from_the_top_in_each_language() {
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
    let left = (WINDOW.0 - DIALOG_WIDTH) / 2.;
    for item in [title, new_sheet, open] {
        assert!(item.left >= left, "{item:?}");
        assert!(item.right() <= left + DIALOG_WIDTH, "{item:?}");
        assert!(item.top >= 0. && item.bottom() <= WINDOW.1, "{item:?}");
    }
}
