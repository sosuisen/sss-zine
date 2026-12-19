use std::{
    cell::Cell,
    rc::Rc,
    sync::{Arc, Mutex},
};

use freya_testing::prelude::*;
use sss_zine_core::Language;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand, menu_texts};
use tempfile::TempDir;

use super::color_panel::panel_area;
use super::leaving::{has_label, has_question};
use super::saving::FakeDialog;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{
    cancelled_dialogs, label_area, show_sheet_with_menu_bar, start_with_menu_bar,
};
use super::text::click;
use super::waiting::settle;

const FILE: &str = "ファイル";
const SHEET_SIZE: &str = "台紙サイズ";
const SETTINGS: &str = "設定";
const SETTINGS_TITLE: &str = "台紙の設定";

fn press(runner: &mut TestingRunner, menu_bar: &MenuBar, command: MenuCommand) {
    menu_bar.press(command);
    settle(runner);
}

fn counted_exit() -> (AppExit, Rc<Cell<usize>>) {
    let exits = Rc::new(Cell::new(0));
    let exit = AppExit::new({
        let exits = exits.clone();
        move || exits.set(exits.get() + 1)
    });
    (exit, exits)
}

fn start(dir: &TempDir, dialog: &FakeDialog, menu_bar: &MenuBar) -> TestingRunner {
    start_with_menu_bar(
        dir.path(),
        dialog.dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    )
}

fn show_sheet(dir: &TempDir, dialog: &FakeDialog, menu_bar: &MenuBar) -> TestingRunner {
    show_sheet_with_menu_bar(
        dir.path(),
        dialog.dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    )
}

// メニューバーがあるとき、ウィンドウにファイルのメニューの行がない。
#[test]
fn window_has_no_file_menu_with_a_menu_bar() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        MenuBar::new(),
    );

    assert!(!has_label(&runner, FILE));
}

// 台紙を作る前に、メニューバーの「新規...」で、台紙サイズのダイアログが出る。
#[test]
fn new_item_of_the_menu_bar_shows_the_size_dialog_before_the_sheet() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = start_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    assert!(!has_label(&runner, SHEET_SIZE));

    press(&mut runner, &menu_bar, MenuCommand::New);

    assert!(has_label(&runner, SHEET_SIZE));
}

// メニューバーの「開く...」で、開くファイルを尋ねる。
#[test]
fn open_item_of_the_menu_bar_asks_the_file_to_open() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = start(&dir, &dialog, &menu_bar);

    press(&mut runner, &menu_bar, MenuCommand::Open);

    assert_eq!(dialog.open_asked(), 1);
}

// メニューバーの「保存」で、台紙をファイルに保存する。
#[test]
fn save_item_of_the_menu_bar_saves_the_sheet() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet(&dir, &dialog, &menu_bar);

    press(&mut runner, &menu_bar, MenuCommand::Save);

    assert!(path.exists());
}

// メニューバーの「別名で保存...」で、保存したあとでも、保存先を尋ねる。
#[test]
fn save_as_item_of_the_menu_bar_asks_where_to_save() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet(&dir, &dialog, &menu_bar);
    press(&mut runner, &menu_bar, MenuCommand::Save);
    assert_eq!(dialog.asked().len(), 1);

    press(&mut runner, &menu_bar, MenuCommand::SaveAs);

    assert_eq!(dialog.asked().len(), 2);
}

// メニューバーの「終了」で、保存していない変更がなければ、すぐに終わる。
#[test]
fn quit_item_of_the_menu_bar_ends_the_app_without_unsaved_changes() {
    let dir = TempDir::new().unwrap();
    let (exit, exits) = counted_exit();
    let menu_bar = MenuBar::new();
    let mut runner = start_with_menu_bar(dir.path(), cancelled_dialogs(), exit, menu_bar.clone());

    press(&mut runner, &menu_bar, MenuCommand::Quit);

    assert_eq!(exits.get(), 1);
}

// 保存していない変更があるとき、メニューバーの「新規...」「開く...」「終了」は、先に保存するかを尋ねる。元の操作は、まだ動かない。
#[test]
fn leaving_items_of_the_menu_bar_ask_first_with_unsaved_changes() {
    for command in [MenuCommand::New, MenuCommand::Open, MenuCommand::Quit] {
        let dir = TempDir::new().unwrap();
        let dialog = FakeDialog::default();
        let menu_bar = MenuBar::new();
        let (exit, exits) = counted_exit();
        let mut runner =
            show_sheet_with_menu_bar(dir.path(), dialog.dialogs(), exit, menu_bar.clone());

        press(&mut runner, &menu_bar, command);

        assert!(has_question(&runner), "{command:?}");
        assert_eq!(exits.get(), 0, "{command:?}");
        assert!(!has_label(&runner, SHEET_SIZE), "{command:?}");
        assert_eq!(dialog.open_asked(), 0, "{command:?}");
    }
}

// 台紙を作る前は、メニューバーの「保存」「別名で保存...」は何もしない。
#[test]
fn save_items_of_the_menu_bar_do_nothing_before_the_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let menu_bar = MenuBar::new();
    let mut runner = start(&dir, &dialog, &menu_bar);

    press(&mut runner, &menu_bar, MenuCommand::Save);
    press(&mut runner, &menu_bar, MenuCommand::SaveAs);

    assert!(dialog.asked().is_empty());
}

// 保存するかを尋ねている間は、メニューバーの「保存」「別名で保存...」は何もしない。
#[test]
fn save_items_of_the_menu_bar_do_nothing_while_the_question_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet(&dir, &dialog, &menu_bar);
    press(&mut runner, &menu_bar, MenuCommand::Quit);
    assert!(has_question(&runner));

    press(&mut runner, &menu_bar, MenuCommand::Save);
    press(&mut runner, &menu_bar, MenuCommand::SaveAs);

    assert!(dialog.asked().is_empty());
    assert!(has_question(&runner));
}

// 台紙サイズのダイアログが出ている間は、メニューバーの「開く...」は何もしない。
#[test]
fn open_item_of_the_menu_bar_does_nothing_while_the_size_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = start(&dir, &dialog, &menu_bar);
    press(&mut runner, &menu_bar, MenuCommand::New);
    assert!(has_label(&runner, SHEET_SIZE));

    press(&mut runner, &menu_bar, MenuCommand::Open);

    assert_eq!(dialog.open_asked(), 0);
}

// 台紙の設定のダイアログが出ている間は、メニューバーの「新規...」は何もしない。
#[test]
fn new_item_of_the_menu_bar_does_nothing_while_the_settings_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet(&dir, &dialog, &menu_bar);
    let settings = label_area(&runner, |label| label == SETTINGS).expect("missing the settings");
    click(&mut runner, settings.center());
    assert!(has_label(&runner, SETTINGS_TITLE));

    press(&mut runner, &menu_bar, MenuCommand::New);

    assert!(!has_question(&runner));
}

// OSのファイルのダイアログが出ている間は、メニューバーの「開く...」は何もしない。
#[test]
fn open_item_of_the_menu_bar_does_nothing_while_the_file_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.hold_open(true);
    let menu_bar = MenuBar::new();
    let mut runner = start(&dir, &dialog, &menu_bar);
    press(&mut runner, &menu_bar, MenuCommand::Open);
    assert_eq!(dialog.open_asked(), 1);

    press(&mut runner, &menu_bar, MenuCommand::Open);

    assert_eq!(dialog.open_asked(), 1);
}

// 保存する変更がないときは、メニューバーの「保存」は何もしない。
#[test]
fn save_item_of_the_menu_bar_does_nothing_without_unsaved_changes() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet(&dir, &dialog, &menu_bar);
    press(&mut runner, &menu_bar, MenuCommand::Save);
    assert_eq!(dialog.asked().len(), 1);

    press(&mut runner, &menu_bar, MenuCommand::Save);

    assert_eq!(dialog.asked().len(), 1);
    assert_eq!(dialog.answers_taken(), 1);
}

// ダイアログが出ている間も、メニューバーの「終了」は効く。保存していない変更があれば、保存するかを尋ねる。
#[test]
fn quit_item_of_the_menu_bar_asks_while_the_settings_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet(&dir, &dialog, &menu_bar);
    let settings = label_area(&runner, |label| label == SETTINGS).expect("missing the settings");
    click(&mut runner, settings.center());
    assert!(has_label(&runner, SETTINGS_TITLE));

    press(&mut runner, &menu_bar, MenuCommand::Quit);

    assert!(has_question(&runner));
}

// ダイアログが出ている間も、メニューバーの「終了」は効く。保存していない変更がなければ、すぐに終わる。
#[test]
fn quit_item_of_the_menu_bar_ends_the_app_while_the_size_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let (exit, exits) = counted_exit();
    let menu_bar = MenuBar::new();
    let mut runner = start_with_menu_bar(dir.path(), cancelled_dialogs(), exit, menu_bar.clone());
    press(&mut runner, &menu_bar, MenuCommand::New);
    assert!(has_label(&runner, SHEET_SIZE));

    press(&mut runner, &menu_bar, MenuCommand::Quit);

    assert_eq!(exits.get(), 1);
}

// 台紙の設定のダイアログで背景色のパネルを開いたまま、メニューバーの「終了」で保存するかを尋ねられると、パネルは閉じる。
#[test]
fn background_color_panel_closes_when_quit_asks_over_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet(&dir, &dialog, &menu_bar);
    let settings = label_area(&runner, |label| label == SETTINGS).expect("missing the settings");
    click(&mut runner, settings.center());
    let picker = group_area(&runner, "背景色の選択").expect("missing the color picker");
    click(&mut runner, (picker.left + 20., picker.top + 12.));
    assert!(panel_area(&runner).is_some());

    press(&mut runner, &menu_bar, MenuCommand::Quit);

    assert!(has_question(&runner));
    assert!(panel_area(&runner).is_none());
}

// メニューバーの文字は、言語ごとに、同じ訳のファイルから作られる。
#[test]
fn menu_bar_texts_follow_the_language() {
    let english = menu_texts(Language::English);
    let japanese = menu_texts(Language::Japanese);

    assert_eq!(english.file, "File");
    assert_eq!(english.about, "About sss-zine");
    assert_eq!(english.settings, "Settings...");
    assert_eq!(english.quit, "Quit sss-zine");
    assert_eq!(english.command(MenuCommand::SaveAs), "Save as...");
    assert_eq!(japanese.file, "ファイル");
    assert_eq!(japanese.about, "sss-zineについて");
    assert_eq!(japanese.settings, "設定...");
    assert_eq!(japanese.quit, "sss-zineを終了");
    assert_eq!(japanese.command(MenuCommand::SaveAs), "別名で保存...");
}

// アプリの設定で言語を選ぶと、メニューバーに、その言語が知らされる。
#[test]
fn chosen_language_is_told_to_the_menu_bar() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let told = Arc::new(Mutex::new(Vec::new()));
    menu_bar.on_language({
        let told = told.clone();
        move |language| told.lock().unwrap().push(language)
    });
    let mut runner = start(&dir, &dialog, &menu_bar);
    told.lock().unwrap().clear();

    press(&mut runner, &menu_bar, MenuCommand::AppSettings);
    let english = label_area(&runner, |label| label == "English").unwrap();
    click(&mut runner, english.center());

    assert_eq!(*told.lock().unwrap(), [Language::English]);
}
