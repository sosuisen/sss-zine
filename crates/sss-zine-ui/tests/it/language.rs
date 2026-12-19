use std::{cell::Cell, path::Path};

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::format_dialog::choice;
use super::saving::FakeDialog;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{label_area, show_sheet, start, start_with_dialogs};
use super::text::click;

const WINDOW: (f32, f32) = (1024., 768.);

thread_local! {
    static IS_ENGLISH: Cell<bool> = const { Cell::new(false) };
}

/// Returns `japanese` or `english`, the text in the language that the test runs in.
pub(super) fn tr(japanese: &'static str, english: &'static str) -> &'static str {
    if IS_ENGLISH.get() { english } else { japanese }
}

/// Runs `check` once with a Japanese OS, and once with an English OS.
///
/// The width of a text differs between the languages. A text that fits in one language may not
/// fit in the other.
pub(super) fn in_each_language(check: impl Fn()) {
    for is_english in [false, true] {
        IS_ENGLISH.set(is_english);
        check();
    }
    IS_ENGLISH.set(false);
}

pub(super) fn start_in_english(settings_dir: &Path) -> TestingRunner {
    std::fs::write(settings_dir.join("settings.json"), r#"{"language": "en"}"#).unwrap();
    let mut runner = start(settings_dir, WINDOW, 1.);
    runner.sync_and_update();
    runner
}

fn show_sheet_in_english(settings_dir: &Path, dialog: &FakeDialog) -> TestingRunner {
    std::fs::write(
        settings_dir.join("settings.json"),
        r#"{"language": "en", "sheet_width": 600, "sheet_height": 400}"#,
    )
    .unwrap();
    let mut runner = start_with_dialogs(settings_dir, WINDOW, 1., dialog.dialogs());
    runner.sync_and_update();
    press_label(&mut runner, "New");
    press_label(&mut runner, "Create");
    runner
}

pub(super) fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

// 設定の言語が英語なら、スタートアップダイアログのボタンは英語である。
#[test]
fn start_up_dialog_is_in_english_when_the_language_is_english() {
    let dir = TempDir::new().unwrap();

    let runner = start_in_english(dir.path());

    assert!(has_label(&runner, "New"));
    assert!(has_label(&runner, "Open a saved file"));
    assert!(!has_label(&runner, "新規作成"));
}

fn press_label(runner: &mut TestingRunner, text: &str) {
    let area = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"));
    click(runner, area.center());
}

// アプリの設定のダイアログで「English」を押すと、その場で、ダイアログの見出しが英語になる。「日本語」を押すと、日本語に戻る。
#[test]
fn chosen_language_changes_the_text_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    press_label(&mut runner, "ファイル");
    press_label(&mut runner, "アプリの設定...");

    press_label(&mut runner, "English");

    assert!(has_label(&runner, "App settings"));
    assert!(!has_label(&runner, "アプリの設定"));

    press_label(&mut runner, "日本語");

    assert!(has_label(&runner, "アプリの設定"));
}

// 設定の言語が英語なら、ファイルのメニューとその項目は英語である。
#[test]
fn file_menu_is_in_english_when_the_language_is_english() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_in_english(dir.path(), &FakeDialog::default());

    press_label(&mut runner, "File");

    assert!(has_label(&runner, "Save as..."));
    assert!(has_label(&runner, "App settings..."));
    assert!(!has_label(&runner, "別名で保存..."));
}

// 設定の言語が英語なら、オブジェクトがないときのオブジェクトパネルの文は英語である。
#[test]
fn object_panel_is_in_english_when_the_language_is_english() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet_in_english(dir.path(), &FakeDialog::default());

    assert!(has_label(&runner, "No objects"));
    assert!(!has_label(&runner, "オブジェクトはありません"));
}

// 設定の言語が英語なら、保存する場所を尋ねるダイアログの既定のファイル名は「Untitled.zine」である。
#[test]
fn untitled_save_name_is_in_english_when_the_language_is_english() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show_sheet_in_english(dir.path(), &dialog);

    press_label(&mut runner, "Save");

    assert_eq!(dialog.asked(), ["Untitled.zine"]);
}

// 設定の言語が英語なら、台紙サイズのメニューのはがきの規定値は英語の名前である。
#[test]
fn preset_name_is_in_english_when_the_language_is_english() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_in_english(dir.path());
    press_label(&mut runner, "New");

    press_label(&mut runner, "A4 (144dpi) - 1192x1684");

    assert!(has_label(&runner, "Postcard (288dpi) - 1134x1678"));
    assert!(!has_label(&runner, "はがき(288dpi) - 1134x1678"));
}

// アプリの設定のダイアログで「English」を押すと、色を選ぶパネルの名前も英語になる。
#[test]
fn chosen_language_changes_the_color_picker_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    press_label(&mut runner, "ファイル");
    press_label(&mut runner, "アプリの設定...");
    press_label(&mut runner, "English");
    press_label(&mut runner, "Close");

    press_label(&mut runner, "Settings");
    let picker = group_area(&runner, "Background color picker").expect("missing the color picker");
    click(&mut runner, picker.center());

    assert!(group_area(&runner, "Color picker").is_some());
    assert!(group_area(&runner, "Saturation and value").is_some());
    assert!(group_area(&runner, "色を選ぶパネル").is_none());
}

// アプリの設定の言語の欄では、今の言語の選択肢だけが、選ばれた印を持つ。言語を選ぶと、印もその言語に移る。
#[test]
fn only_the_current_language_has_the_chosen_mark() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    press_label(&mut runner, "ファイル");
    press_label(&mut runner, "アプリの設定...");
    let is_chosen = |runner: &TestingRunner, name| {
        choice(runner, name)
            .expect("missing the language choice")
            .is_selected
    };
    assert!(!is_chosen(&runner, "English"));
    assert!(is_chosen(&runner, "日本語"));

    press_label(&mut runner, "English");

    assert!(is_chosen(&runner, "English"));
    assert!(!is_chosen(&runner, "日本語"));
}

// 設定の言語が英語なら、台紙サイズのダイアログの横と縦の欄の名前は「Width」と「Height」である。
#[test]
fn size_fields_are_named_in_english_when_the_language_is_english() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_in_english(dir.path());

    press_label(&mut runner, "New");

    assert!(has_label(&runner, "Width"));
    assert!(has_label(&runner, "Height"));
    assert!(!has_label(&runner, "横"));
}
