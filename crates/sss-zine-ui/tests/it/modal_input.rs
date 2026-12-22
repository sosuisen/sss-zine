use freya::prelude::*;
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
use super::missing_font_dialog::{MISSING, file_with_fonts, notice, started_with};
use super::save_key::press_s;
use super::saving::{FakeDialog, show};
use super::sheet_settings::{click_the_dialog_width, dialog_field_texts};
use super::sheet_view::{
    assert_near, drop_files, has_sheet_size, plain_png, send_files, sheet_area,
    sheet_is_highlighted, show_sheet_with_menu_bar,
};
use super::size_fields::width_name;
use super::text::{items, press_add_text};
use super::waiting::settle;
use super::zooming::{
    hold_shortcut_key, press_with_shortcut_key, release_shortcut_key, turn_wheel,
};

const POINTS: &str = "POINTS";
const LETTER_SPACING: &str = "文字の間隔";
pub(super) const APP_SETTINGS: &str = "アプリの設定";
pub(super) const SHEET_SETTINGS: &str = "台紙の設定";
const SHEET_SIZE: &str = "台紙サイズ";
pub(super) const ABOUT: &str = "(c) Hidekazu Kubota";
const PLACEMENTS: &str = "背景画像の置き方";
const RED: [u8; 3] = [255, 0, 0];

pub(super) fn with_menu_bar(
    dir: &TempDir,
    dialog: &FakeDialog,
    menu_bar: &MenuBar,
) -> TestingRunner {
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

pub(super) fn show_placements(runner: &mut TestingRunner, dir: &TempDir) {
    let file = plain_png(dir.path(), "background.png", 100, RED);
    drop_on_the_row(runner, &[file]);
    assert!(has_label(runner, PLACEMENTS));
}

pub(super) fn show_failure(runner: &mut TestingRunner) {
    open_menu(runner);
    press(runner, "shapes");
    press(runner, PROBE_NAME);
    assert!(has_label(runner, UNUSABLE));
}

pub(super) fn press_menu(runner: &mut TestingRunner, menu_bar: &MenuBar, command: MenuCommand) {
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
    assert!(has_label(&runner, APP_SETTINGS));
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

pub(super) fn wait_for_the_file_dialog(
    runner: &mut TestingRunner,
    dialog: &FakeDialog,
    menu_bar: &MenuBar,
) {
    dialog.hold_open(true);
    press_menu(runner, menu_bar, MenuCommand::Open);
    press_discard(runner);
    settle(runner);
    assert_eq!(dialog.open_asked(), 1);
}

fn press_enter(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Enter));
    settle(runner);
}

// 台紙の設定のダイアログの横の欄にフォーカスがあるまま、その上に保存を確かめるダイアログが出ると、数字とEnterを打っても、欄の値も台紙のサイズも変わらない。
#[test]
fn digits_typed_over_the_save_question_do_not_reach_the_settings_dialog_below() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    click_label(&mut runner, "設定");
    let before = dialog_field_texts(&runner);
    click_the_dialog_width(&mut runner);

    press_menu(&mut runner, &menu_bar, MenuCommand::Quit);
    assert!(has_question(&runner));
    type_digits(&mut runner);
    press_enter(&mut runner);

    assert_eq!(dialog_field_texts(&runner), before);
    let [width, height] = [&before[0], &before[1]].map(|text| text.parse().unwrap());
    assert!(has_sheet_size(&runner, width, height));
}

// 台紙の設定のダイアログの横の欄に値を打った後に、その上に保存を確かめるダイアログが出ると、欄のフォーカスが外れ、打った値が台紙のサイズになる。
#[test]
fn size_typed_before_the_save_question_goes_into_the_sheet() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    click_label(&mut runner, "設定");
    click_the_dialog_width(&mut runner);
    runner.press_key(Key::Named(NamedKey::Backspace));
    settle(&mut runner);
    let typed = dialog_field_texts(&runner);
    let [width, height] = [&typed[0], &typed[1]].map(|text| text.parse().unwrap());
    assert!(!has_sheet_size(&runner, width, height));

    press_menu(&mut runner, &menu_bar, MenuCommand::Quit);

    assert!(has_question(&runner));
    assert!(has_sheet_size(&runner, width, height));
}

// 台紙サイズのダイアログの横の欄にフォーカスがあるまま、その上に保存を確かめるダイアログが出ると、数字を打っても、欄の値は変わらない。
#[test]
fn digits_typed_over_the_save_question_do_not_reach_the_size_dialog_below() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::New);
    press_discard(&mut runner);
    settle(&mut runner);
    assert!(has_label(&runner, SHEET_SIZE));
    let before = dialog_field_texts(&runner);
    click_the_dialog_width(&mut runner);

    press_menu(&mut runner, &menu_bar, MenuCommand::Quit);
    assert!(has_question(&runner));
    type_digits(&mut runner);

    assert_eq!(dialog_field_texts(&runner), before);
}

// 描画オプションの数の欄にフォーカスがあるまま、背景画像の置き方を選ぶダイアログを出して数字を打っても、下の欄には入らない。
#[test]
fn digits_typed_over_the_placements_do_not_reach_the_drawing_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir, &MenuBar::new());
    let before = input(&runner, POINTS).text;
    focus(&mut runner, POINTS);

    show_placements(&mut runner, &dir);
    type_digits(&mut runner);

    assert_eq!(input(&runner, POINTS).text, before);
}

// OSのファイルのダイアログの答えを待つ間に、「台紙」の行に画像ファイルをドロップしても、背景画像の置き方を選ぶダイアログは出ない。
#[test]
fn drop_on_the_sheet_row_while_the_file_dialog_is_open_does_nothing() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &dialog, &menu_bar);
    wait_for_the_file_dialog(&mut runner, &dialog, &menu_bar);
    let file = plain_png(dir.path(), "dropped.png", 100, RED);

    drop_on_the_row(&mut runner, &[file]);

    assert!(!has_label(&runner, PLACEMENTS));
    assert_eq!(items(&runner).len(), 0);
}

// アプリの設定、「このアプリについて」、保存を確かめるダイアログのどれが出ている間も、「台紙」の行の位置に画像ファイルをドロップしても、何も起きない。
#[test]
fn drop_on_the_sheet_row_under_a_menu_dialog_does_nothing() {
    for command in [
        MenuCommand::AppSettings,
        MenuCommand::About,
        MenuCommand::New,
    ] {
        let dir = TempDir::new().unwrap();
        let menu_bar = MenuBar::new();
        let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
        press_menu(&mut runner, &menu_bar, command);
        let file = plain_png(dir.path(), "dropped.png", 100, RED);

        drop_on_the_row(&mut runner, &[file]);

        assert!(!has_label(&runner, PLACEMENTS), "{command:?}");
        assert_eq!(items(&runner).len(), 0, "{command:?}");
    }
}

// 図形を加えられなかったエラーのダイアログが出ている間に、「台紙」の行の位置に画像ファイルをドロップしても、何も起きない。
#[test]
fn drop_on_the_sheet_row_under_the_shape_failure_does_nothing() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/sample.wasm", REFUSING);
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &MenuBar::new());
    show_failure(&mut runner);
    let file = plain_png(dir.path(), "dropped.png", 100, RED);

    drop_on_the_row(&mut runner, &[file]);

    assert!(!has_label(&runner, PLACEMENTS));
    assert_eq!(items(&runner).len(), 0);
}

// 機械にないフォントのダイアログが出ている間に画像ファイルをドロップしても、台紙には何も足されない。
#[test]
fn drop_while_the_missing_fonts_are_told_adds_nothing() {
    let dir = TempDir::new().unwrap();
    let file = file_with_fonts(dir.path(), &[MISSING]);
    let mut runner = started_with(dir.path(), file);
    assert!(notice(&runner));
    let before = items(&runner).len();

    drop_on_the_sheet(&mut runner, &dir);

    assert_eq!(items(&runner).len(), before);
}

fn check_that_the_wheel_changes_nothing(
    runner: &mut TestingRunner,
    show_dialog: impl FnOnce(&mut TestingRunner),
) {
    for _ in 0..4 {
        press_with_shortcut_key(runner, "+");
    }
    release_shortcut_key(runner);
    let center = (512., 400.);
    let start = sheet_area(runner);
    turn_wheel(runner, center, -53.);
    let before = sheet_area(runner);
    assert_near(before.top, start.top - 53.);

    show_dialog(runner);
    turn_wheel(runner, center, -53.);
    assert_near(sheet_area(runner).top, before.top);

    hold_shortcut_key(runner);
    turn_wheel(runner, center, 53.);
    assert_near(sheet_area(runner).width, before.width);
}

// OSのファイルのダイアログの答えを待つ間は、ホイールを回しても表示は動かず、ショートカットのキーを押しながら回しても倍率は変わらない。
#[test]
fn wheel_changes_nothing_while_the_file_dialog_is_open() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &dialog, &menu_bar);

    check_that_the_wheel_changes_nothing(&mut runner, |runner| {
        wait_for_the_file_dialog(runner, &dialog, &menu_bar);
    });
}

// 図形を加えられなかったエラーのダイアログが出ている間は、ホイールを回しても表示は動かず、ショートカットのキーを押しながら回しても倍率は変わらない。
#[test]
fn wheel_changes_nothing_while_the_shape_failure_is_shown() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/sample.wasm", REFUSING);
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &MenuBar::new());

    check_that_the_wheel_changes_nothing(&mut runner, show_failure);
}

// ダイアログが出ている間に画像ファイルをウィンドウの上にドラッグしても、台紙の枠は強調されない。
#[test]
fn sheet_is_not_highlighted_while_a_file_is_dragged_over_a_dialog() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::AppSettings);
    let file = plain_png(dir.path(), "dragged.png", 100, RED);

    send_files(&mut runner, FileEventName::FileHover, &[file], (5., 5.));

    assert!(!sheet_is_highlighted(&runner));
}

// 画像ファイルをウィンドウの上にドラッグしている間にダイアログが出ると、台紙の枠の強調は消える。
#[test]
fn highlight_ends_when_a_dialog_opens_during_the_drag() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    let file = plain_png(dir.path(), "dragged.png", 100, RED);
    send_files(&mut runner, FileEventName::FileHover, &[file], (5., 5.));
    assert!(sheet_is_highlighted(&runner));

    press_menu(&mut runner, &menu_bar, MenuCommand::AppSettings);

    assert!(!sheet_is_highlighted(&runner));
}

// 台紙の設定のダイアログの横の欄に打っている間に、OSのファイルのダイアログが取り消されても、欄のフォーカスは外れない。打ちかけの値は台紙に入らず、続けて打てる。
#[test]
fn cancelled_file_dialog_keeps_the_focus_of_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.hold_background(true);
    let mut runner = with_menu_bar(&dir, &dialog, &MenuBar::new());
    click_label(&mut runner, "設定");
    let before = dialog_field_texts(&runner);
    let [width, height] = [&before[0], &before[1]].map(|text| text.parse().unwrap());
    click_label(&mut runner, "選択");
    assert_eq!(dialog.background_asked(), 1);
    click_the_dialog_width(&mut runner);
    runner.press_key(Key::Named(NamedKey::Backspace));
    settle(&mut runner);

    dialog.hold_background(false);
    settle(&mut runner);

    assert!(has_sheet_size(&runner, width, height));
    type_digits(&mut runner);
    let typed = &before[0][..before[0].len() - 1];
    assert_eq!(dialog_field_texts(&runner)[0], format!("{typed}9"));
    click_label(&mut runner, "閉じる");
    assert!(!has_label(&runner, SHEET_SETTINGS));
}

// 台紙サイズのダイアログで規定値の一覧を開いたまま、その上に保存を確かめるダイアログが出ると、一覧は閉じ、台紙サイズのダイアログは残る。
#[test]
fn preset_list_closes_when_the_save_question_appears_over_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::New);
    press_discard(&mut runner);
    settle(&mut runner);
    click_label(&mut runner, "ユーザー指定値");
    assert!(has_label(&runner, "1:1 - 1000x1000"));

    press_menu(&mut runner, &menu_bar, MenuCommand::Quit);

    assert!(has_question(&runner));
    assert!(!has_label(&runner, "1:1 - 1000x1000"));
    assert!(has_label(&runner, SHEET_SIZE));
}

// 台紙サイズのダイアログで規定値の一覧を開いたまま保存を確かめるダイアログが出て、それをEscで閉じたあと、Tabで規定値のボタンに戻っても、一覧は開かない。
#[test]
fn preset_list_stays_closed_after_the_save_question_is_closed_with_escape() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    press_menu(&mut runner, &menu_bar, MenuCommand::New);
    press_discard(&mut runner);
    settle(&mut runner);
    click_label(&mut runner, "ユーザー指定値");
    press_menu(&mut runner, &menu_bar, MenuCommand::Quit);
    assert!(has_question(&runner));

    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);
    assert!(!has_question(&runner));
    for _ in 0..30 {
        if super::waiting::focused_role(&mut runner) == Some(AccessibilityRole::ComboBox) {
            break;
        }
        runner.press_key(Key::Named(NamedKey::Tab));
        settle(&mut runner);
    }

    assert_eq!(
        super::waiting::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    assert!(!has_label(&runner, "1:1 - 1000x1000"));
}
