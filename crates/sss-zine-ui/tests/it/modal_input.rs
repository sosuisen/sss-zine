use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::background_image::click_label;
use super::background_image_drop::drop_on_the_row;
use super::drawing_menu::{PROBE, PROBE_NAME, REFUSING, UNUSABLE, open_menu, press, put};
use super::drawing_options::reveal;
use super::format_spacing::{focus, input};
use super::leaving::{has_label, has_question, press_discard};
use super::save_key::press_s;
use super::saving::{FakeDialog, show};
use super::sheet_view::{drop_files, plain_png, sheet_area, show_sheet_with_menu_bar};
use super::size_fields::width_name;
use super::text::{items, press_add_text};
use super::waiting::settle;

const POINTS: &str = "POINTS";
const LETTER_SPACING: &str = "文字の間隔";
const APP_SETTINGS: &str = "アプリの設定";
const SHEET_SETTINGS: &str = "台紙の設定";
const SHEET_SIZE: &str = "台紙サイズ";
const ABOUT: &str = "(c) Hidekazu Kubota";
const PLACEMENTS: &str = "背景画像の置き方";
const RED: [u8; 3] = [255, 0, 0];

fn with_menu_bar(dir: &TempDir, dialog: &FakeDialog, menu_bar: &MenuBar) -> TestingRunner {
    show_sheet_with_menu_bar(
        dir.path(),
        dialog.dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    )
}

fn with_drawing(dir: &TempDir, menu_bar: &MenuBar) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = with_menu_bar(dir, &FakeDialog::default(), menu_bar);
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    reveal(&mut runner, POINTS);
    runner
}

fn show_placements(runner: &mut TestingRunner, dir: &TempDir) {
    let file = plain_png(dir.path(), "background.png", 100, RED);
    drop_on_the_row(runner, &[file]);
    assert!(has_label(runner, PLACEMENTS));
}

fn show_failure(runner: &mut TestingRunner) {
    open_menu(runner);
    press(runner, "shapes");
    press(runner, PROBE_NAME);
    assert!(has_label(runner, UNUSABLE));
}

fn press_menu(runner: &mut TestingRunner, menu_bar: &MenuBar, command: MenuCommand) {
    menu_bar.press(command);
    settle(runner);
}

fn type_digits(runner: &mut TestingRunner) {
    runner.write_text("9");
    settle(runner);
}

fn drop_on_the_sheet(runner: &mut TestingRunner, dir: &TempDir) {
    let file = plain_png(dir.path(), "dropped.png", 100, RED);
    let center = sheet_area(runner).center();
    drop_files(runner, &[file], center);
    settle(runner);
}

// 描画オプションの数の欄にフォーカスがあるまま、メニューバーからアプリの設定のダイアログを出して数字を打っても、下の欄には入らない。
#[test]
fn digits_typed_over_the_app_settings_do_not_reach_the_drawing_field() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_drawing(&dir, &menu_bar);
    let before = input(&runner, POINTS).text;
    focus(&mut runner, POINTS);

    press_menu(&mut runner, &menu_bar, MenuCommand::AppSettings);
    assert!(has_label(&runner, APP_SETTINGS));
    type_digits(&mut runner);

    assert_eq!(input(&runner, POINTS).text, before);
}

// 描画オプションの数の欄にフォーカスがあるまま、保存を確かめるダイアログを出して数字を打っても、下の欄には入らない。
#[test]
fn digits_typed_over_the_save_question_do_not_reach_the_drawing_field() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_drawing(&dir, &menu_bar);
    let before = input(&runner, POINTS).text;
    focus(&mut runner, POINTS);

    press_menu(&mut runner, &menu_bar, MenuCommand::New);
    assert!(has_question(&runner));
    type_digits(&mut runner);

    assert_eq!(input(&runner, POINTS).text, before);
}

// 書式のダイアログの文字の間隔の欄にフォーカスがあるまま、「このアプリについて」のダイアログを出して数字を打っても、ダイアログを閉じた後の欄の値は変わらない。
#[test]
fn digits_typed_over_the_about_dialog_do_not_reach_the_format_field() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_add_text(&mut runner);
    settle(&mut runner);
    let before = input(&runner, LETTER_SPACING).text;
    focus(&mut runner, LETTER_SPACING);

    press_menu(&mut runner, &menu_bar, MenuCommand::About);
    assert!(has_label(&runner, ABOUT));
    type_digits(&mut runner);
    click_label(&mut runner, "OK");

    assert!(!has_label(&runner, ABOUT));
    assert_eq!(input(&runner, LETTER_SPACING).text, before);
}

// オブジェクトパネルの幅の欄にフォーカスがあるまま、アプリの設定のダイアログを出して数字を打っても、下の欄には入らない。
#[test]
fn digits_typed_over_the_app_settings_do_not_reach_the_width_field() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_add_text(&mut runner);
    settle(&mut runner);
    let before = input(&runner, width_name()).text;
    focus(&mut runner, width_name());

    press_menu(&mut runner, &menu_bar, MenuCommand::AppSettings);
    type_digits(&mut runner);

    assert_eq!(input(&runner, width_name()).text, before);
}

// 台紙の設定のダイアログが出ている間に画像ファイルをドロップしても、台紙には何も足されない。
#[test]
fn drop_while_the_sheet_settings_are_shown_adds_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &MenuBar::new());
    click_label(&mut runner, "設定");
    assert!(has_label(&runner, SHEET_SETTINGS));

    drop_on_the_sheet(&mut runner, &dir);

    assert_eq!(items(&runner).len(), 0);
}

// アプリの設定のダイアログが出ている間に画像ファイルをドロップしても、台紙には何も足されない。
#[test]
fn drop_while_the_app_settings_are_shown_adds_nothing() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::AppSettings);

    drop_on_the_sheet(&mut runner, &dir);

    assert!(has_label(&runner, APP_SETTINGS));
    assert_eq!(items(&runner).len(), 0);
}

// 「このアプリについて」のダイアログが出ている間に画像ファイルをドロップしても、台紙には何も足されない。
#[test]
fn drop_while_the_about_dialog_is_shown_adds_nothing() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::About);

    drop_on_the_sheet(&mut runner, &dir);

    assert!(has_label(&runner, ABOUT));
    assert_eq!(items(&runner).len(), 0);
}

// 保存を確かめるダイアログが出ている間に画像ファイルをドロップしても、台紙には何も足されない。
#[test]
fn drop_while_the_save_question_is_shown_adds_nothing() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::New);

    drop_on_the_sheet(&mut runner, &dir);

    assert!(has_question(&runner));
    assert_eq!(items(&runner).len(), 0);
}

// 台紙サイズのダイアログが出ている間に画像ファイルをドロップしても、後ろの台紙には何も足されない。
#[test]
fn drop_while_the_size_dialog_is_shown_adds_nothing() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::New);
    press_discard(&mut runner);
    settle(&mut runner);
    assert!(has_label(&runner, SHEET_SIZE));

    drop_on_the_sheet(&mut runner, &dir);

    assert_eq!(items(&runner).len(), 0);
}

// OSのファイルのダイアログの答えを待つ間に画像ファイルをドロップしても、台紙には何も足されない。
#[test]
fn drop_while_the_file_dialog_is_open_adds_nothing() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.hold_open(true);
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &dialog, &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::Open);
    press_discard(&mut runner);
    settle(&mut runner);
    assert_eq!(dialog.open_asked(), 1);

    drop_on_the_sheet(&mut runner, &dir);

    assert_eq!(items(&runner).len(), 0);
}

// 背景画像の置き方を選ぶダイアログが出ている間は、Ctrl+Sを押しても保存しない。
#[test]
fn save_key_does_nothing_while_the_placements_are_shown() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let mut runner = show(&dir, &FakeDialog::answering(path.clone()));
    show_placements(&mut runner, &dir);

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(!path.exists());
}

// 図形を加えられなかったエラーのダイアログが出ている間は、Ctrl+Sを押しても保存しない。
#[test]
fn save_key_does_nothing_while_the_shape_failure_is_shown() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    put(dir.path(), "shapes/sample.wasm", REFUSING);
    let mut runner = show(&dir, &FakeDialog::answering(path.clone()));
    show_failure(&mut runner);

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(!path.exists());
}

// 背景画像の置き方を選ぶダイアログが出ている間は、メニューバーの「新規...」は何もしない。
#[test]
fn new_item_of_the_menu_bar_does_nothing_while_the_placements_are_shown() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    show_placements(&mut runner, &dir);

    press_menu(&mut runner, &menu_bar, MenuCommand::New);

    assert!(!has_question(&runner));
}

// 図形を加えられなかったエラーのダイアログが出ている間は、メニューバーの「新規...」は何もしない。
#[test]
fn new_item_of_the_menu_bar_does_nothing_while_the_shape_failure_is_shown() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/sample.wasm", REFUSING);
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    show_failure(&mut runner);

    press_menu(&mut runner, &menu_bar, MenuCommand::New);

    assert!(!has_question(&runner));
}

// 図形を加えられなかったエラーのダイアログが出ている間に画像ファイルをドロップしても、台紙には何も足されない。
#[test]
fn drop_while_the_shape_failure_is_shown_adds_nothing() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/sample.wasm", REFUSING);
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &MenuBar::new());
    show_failure(&mut runner);

    drop_on_the_sheet(&mut runner, &dir);

    assert!(has_label(&runner, UNUSABLE));
    assert_eq!(items(&runner).len(), 0);
}
