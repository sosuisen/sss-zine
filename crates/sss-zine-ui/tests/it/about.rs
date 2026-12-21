use std::{cell::RefCell, rc::Rc};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, Browser, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::file_menu::menu_item;
use super::format_dialog::press_escape;
use super::language::{in_each_language, tr};
use super::leaving::has_label;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, show_sheet, show_sheet_with_browser,
    start_with_menu_bar,
};
use super::text::{add_sample_text, click, items};
use super::typing::type_characters;
use super::waiting::{settle, wait_until};

const WINDOW: (f32, f32) = (1024., 768.);
const FILE: &str = "ファイル";
const ABOUT: &str = "このアプリについて";
const QUIT: &str = "終了";
const URL: &str = "https://github.com/sosuisen/sss-zine/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";
const OK: &str = "OK";
const SHEET_SIZE: &str = "台紙サイズ";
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
    press_label(runner, tr(FILE, "File"));
    let item = menu_item(runner, tr(ABOUT, "About sss-zine"));
    click(runner, item.center());
}

fn dialog(runner: &TestingRunner) -> Option<(String, Area)> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Dialog).then(|| {
            let name = accessibility.builder.label().unwrap_or_default();
            (name.to_owned(), area_of(&node))
        })
    })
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
    assert!(has_label(&runner, COPYRIGHT));

    press_label(&mut runner, OK);

    assert!(!has_label(&runner, COPYRIGHT));
}

// 「このアプリについて」のダイアログは、Escを押すと閉じる。
#[test]
fn escape_closes_the_about_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    open_about(&mut runner);
    assert!(has_label(&runner, COPYRIGHT));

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

// 「このアプリについて」の項目と、そのダイアログの名前は、画面の言語で書かれる。英語では「About sss-zine」である。
#[test]
fn about_item_and_its_dialog_are_named_in_the_language_of_the_screen() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

        open_about(&mut runner);

        let name = dialog(&runner).map(|(name, _)| name);
        assert_eq!(name.as_deref(), Some(tr(ABOUT, "About sss-zine")));
    });
}

fn icon_area(runner: &TestingRunner) -> Option<Area> {
    runner.find(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::Image).then(|| area_of(&node))
    })
}

fn label_of(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |label| label == text).unwrap_or_else(|| panic!("missing label: {text}"))
}

fn is_inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

// 「このアプリについて」のダイアログでは、アイコンの右に、名前とバージョン、URL、著作権が上から並び、その下に「OK」がある。どれもダイアログの中に収まる。日本語でも英語でも同じである。
#[test]
fn about_dialog_puts_the_texts_right_of_the_icon_and_ok_below_inside_it_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
        open_about(&mut runner);
        wait_until(&mut runner, "the icon", |runner| {
            icon_area(runner).is_some()
        });

        let (_, dialog) = dialog(&runner).expect("missing the dialog");
        let icon = icon_area(&runner).expect("missing the icon");
        let texts =
            [name_and_version().as_str(), URL, COPYRIGHT].map(|text| label_of(&runner, text));
        let ok = label_of(&runner, OK);
        for pair in texts.windows(2) {
            assert!(pair[0].bottom() <= pair[1].top, "{pair:?}");
        }
        for text in texts {
            assert!(icon.right() <= text.left, "{icon:?} {text:?}");
            assert!(text.bottom() <= ok.top, "{text:?} {ok:?}");
        }
        for area in texts.into_iter().chain([icon, ok]) {
            assert!(is_inside(dialog, area), "{dialog:?} {area:?}");
        }
    });
}

// 「このアプリについて」のダイアログが出ている間、メニューバーの「新規...」は捨てられる。「OK」で閉じたあとは、「新規...」で台紙サイズのダイアログが出る。
#[test]
fn new_item_of_the_menu_bar_is_dropped_while_the_about_dialog_is_shown() {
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
    assert!(has_label(&runner, COPYRIGHT));

    menu_bar.press(MenuCommand::New);
    settle(&mut runner);

    assert!(!has_label(&runner, SHEET_SIZE));
    press_label(&mut runner, OK);
    assert!(!has_label(&runner, COPYRIGHT));
    menu_bar.press(MenuCommand::New);
    settle(&mut runner);
    assert!(has_label(&runner, SHEET_SIZE));
}

fn item_names(runner: &TestingRunner) -> Vec<String> {
    items(runner).into_iter().map(|item| item.name).collect()
}

// テキストオブジェクトを選んだまま「このアプリについて」のダイアログを出し、文字を打っても、テキストオブジェクトの文字は変わらない。
#[test]
fn about_dialog_keeps_the_typing_from_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let before = item_names(&runner);
    open_about(&mut runner);
    assert!(has_label(&runner, COPYRIGHT));

    type_characters(&mut runner, "x");

    assert_eq!(item_names(&runner), before);
}

// 「このアプリについて」のダイアログのURLは、折り返さずに1行に収まる。日本語でも英語でも同じである。
#[test]
fn url_of_the_about_dialog_fits_in_one_line_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
        open_about(&mut runner);

        let url = label_of(&runner, URL);
        let copyright = label_of(&runner, COPYRIGHT);
        assert!(url.height <= copyright.height, "{url:?} {copyright:?}");
    });
}
