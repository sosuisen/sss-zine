use std::{cell::RefCell, rc::Rc};

use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, Browser, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::file_menu::menu_item;
use super::format_dialog::press_escape;
use super::leaving::has_label;
use super::sheet_view::{
    cancelled_dialogs, label_area, show_sheet, show_sheet_with_browser, start_with_menu_bar,
};
use super::text::click;
use super::waiting::settle;

const WINDOW: (f32, f32) = (1024., 768.);
const FILE: &str = "ファイル";
const ABOUT: &str = "このアプリについて";
const QUIT: &str = "終了";
const URL: &str = "https://github.com/sosuisen/sss-zine/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";
const OK: &str = "OK";
const ITEMS_ABOVE: [&str; 5] = [
    "新規...",
    "開く...",
    "保存",
    "別名で保存...",
    "アプリの設定...",
];

fn name_and_version() -> String {
    format!("sss-zine ver.{}", env!("CARGO_PKG_VERSION"))
}

fn press_label(runner: &mut TestingRunner, text: &str) {
    let area = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"));
    click(runner, area.center());
}

// 「ファイル」のメニューでは、「このアプリについて」が、「終了」のすぐ上に並ぶ。
#[test]
fn file_menu_shows_the_about_item_just_above_quit() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

    press_label(&mut runner, FILE);

    let about = menu_item(&runner, ABOUT).top;
    let quit = menu_item(&runner, QUIT).top;
    assert!(about < quit, "{about} {quit}");
    for item in ITEMS_ABOVE {
        let top = menu_item(&runner, item).top;
        assert!(top < about, "{item}: {top} {about}");
    }
}

fn open_about(runner: &mut TestingRunner) {
    press_label(runner, FILE);
    let item = menu_item(runner, ABOUT);
    click(runner, item.center());
}

// 「このアプリについて」を選ぶと、アプリの名前とバージョン、リポジトリのURL、著作権と「OK」のボタンのダイアログが出る。
#[test]
fn about_item_shows_the_name_version_url_and_copyright() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

    open_about(&mut runner);

    for text in [name_and_version().as_str(), URL, COPYRIGHT, OK] {
        assert!(has_label(&runner, text), "{text}");
    }
}

// macOSのメニューバーの「sss-zineについて」の項目で、台紙を作る前でも、アプリの名前とバージョンのダイアログが出る。
#[test]
fn about_item_of_the_menu_bar_shows_the_name_and_version_before_the_sheet() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = start_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );

    menu_bar.press(MenuCommand::About);
    settle(&mut runner);

    assert!(has_label(&runner, &name_and_version()));
}

// 「このアプリについて」のダイアログは、「OK」を押すと閉じる。
#[test]
fn ok_closes_the_about_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    open_about(&mut runner);

    press_label(&mut runner, OK);

    assert!(!has_label(&runner, COPYRIGHT));
}

// 「このアプリについて」のダイアログは、Escを押すと閉じる。
#[test]
fn escape_closes_the_about_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    open_about(&mut runner);

    press_escape(&mut runner);

    assert!(!has_label(&runner, COPYRIGHT));
}

// ダイアログのURLを押すと、そのURLを既定のブラウザーで開くように、1度だけ頼む。
#[test]
fn pressing_the_url_asks_to_open_it_in_the_browser_once() {
    let dir = TempDir::new().unwrap();
    let opened = Rc::new(RefCell::new(Vec::new()));
    let browser = Browser::new({
        let opened = opened.clone();
        move |url| opened.borrow_mut().push(url.to_owned())
    });
    let mut runner = show_sheet_with_browser(dir.path(), browser);
    open_about(&mut runner);

    press_label(&mut runner, URL);

    assert_eq!(*opened.borrow(), [URL]);
}
