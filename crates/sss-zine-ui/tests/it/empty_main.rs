use std::{cell::Cell, fs, path::PathBuf, rc::Rc};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::background_image::{click_label, is_disabled};
use super::deselecting::button;
use super::drawing_menu::role_areas;
use super::file_menu::menu_item;
use super::format_dialog::press_escape;
use super::language::{in_each_language, tr};
use super::leaving::has_label;
use super::save_key::press_s;
use super::saving::FakeDialog;
use super::sheet_size_dialog::{navigate_with_the_keyboard, tab_to_the_presets};
use super::sheet_view::{
    cancelled_dialogs, drop_files, has_sheet_size, label_area, painted_color, plain_png, png,
    sheet_area, start_empty, start_opening, toolbar_area, write_settings_without_the_start_screen,
};
use super::text::{click, items, labelled_areas};
use super::waiting::settle;
use super::zooming::press_with_shortcut_key;
use super::{SHORTCUT_KEY, keyboard, opening};

const WINDOW: (f32, f32) = (1024., 768.);
const MIDDLE: (f32, f32) = (512., 400.);
const NEW_SHEET: &str = "新規作成";
const OPEN: &str = "開く";
const OPEN_SAVED: &str = "保存したファイルを開く";
const OPEN_FAILED: &str = "ファイルを開けませんでした。";
const SHEET_SIZE: &str = "台紙サイズ";
const CREATE: &str = "作成";
const CANCEL: &str = "キャンセル";
const FILE: &str = "ファイル";
const PANEL: &str = "オブジェクトパネル";
const APP_SETTINGS: &str = "アプリの設定";
const A4: &str = "A4(144dpi) - 1192x1684";
const POSTCARD: &str = "はがき(288dpi) - 1134x1678";
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const WHITE: [u8; 3] = [255, 255, 255];
const BACKDROP: [u8; 3] = [90, 90, 90];

fn start(dir: &TempDir) -> TestingRunner {
    start_with(dir, &FakeDialog::default())
}

fn start_with(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    start_empty(dir.path(), dialog.dialogs(), AppExit::new(|| ()), None)
}

fn drop_on_the_window(runner: &mut TestingRunner, files: &[PathBuf]) {
    drop_files(runner, files, MIDDLE);
    settle(runner);
}

fn is_empty_main(runner: &TestingRunner) -> bool {
    !labelled_areas(runner, tr("ツールバー", "Toolbar")).is_empty()
        && labelled_areas(runner, tr(PANEL, "Object panel")).is_empty()
        && !has_label(runner, tr(OPEN_SAVED, "Open a saved file"))
}

// 開始画面を開かない設定で起動すると、スタートアップダイアログは出ず、台紙のないメインの画面が出る。ツールバーは、ウィンドウの幅いっぱいにある。オブジェクトパネルは出ない。ツールバーの下は、背景だけである。日本語でも英語でも同じである。
#[test]
fn launch_without_the_start_screen_shows_the_main_screen_without_a_sheet() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();

        let mut runner = start(&dir);

        assert!(is_empty_main(&runner));
        let toolbar = toolbar_area(&runner);
        assert_eq!((toolbar.left, toolbar.right()), (0., WINDOW.0));
        assert_eq!(painted_color(&mut runner, MIDDLE), BACKDROP);
        let near_right_edge = (WINDOW.0 - 5., WINDOW.1 - 5.);
        assert_eq!(painted_color(&mut runner, near_right_edge), BACKDROP);
    });
}

// 台紙のない画面のツールバーでは、「新規作成」と「開く」だけが押せる。残りのボタンと、チェックボックスと、入力欄は、押せない。
#[test]
fn only_new_and_open_are_enabled_in_the_toolbar_without_a_sheet() {
    let dir = TempDir::new().unwrap();

    let runner = start(&dir);

    for name in [NEW_SHEET, OPEN] {
        assert!(button(&runner, name).is_enabled, "{name}");
    }
    let toolbar = toolbar_area(&runner);
    let enabled = |role| {
        role_areas(&runner, role)
            .into_iter()
            .filter(|area| toolbar.contains(area.center()))
            .filter(|area| !is_disabled_at(&runner, area.center()))
            .count()
    };
    assert_eq!(enabled(AccessibilityRole::Button), 2);
    assert_eq!(enabled(AccessibilityRole::CheckBox), 0);
    assert_eq!(enabled(AccessibilityRole::TextInput), 0);
    for name in [
        "保存",
        "書き出す",
        "テキストを追加",
        "テキストを追加（縦書き）",
        "図形を追加",
    ] {
        assert!(is_disabled(&runner, name), "{name}");
    }
}

fn is_disabled_at(runner: &TestingRunner, at: (f32, f32)) -> bool {
    !runner
        .find_many(|node, element| {
            let is_over = super::sheet_view::area_of(&node).contains(at);
            (is_over && element.accessibility().builder.is_disabled()).then_some(())
        })
        .is_empty()
}

// 台紙のない画面で押せないボタンをクリックしても、台紙はできず、何も出ない。
#[test]
fn disabled_buttons_do_nothing_without_a_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = start_with(&dir, &dialog);

    for name in ["保存", "書き出す", "テキストを追加", "図形を追加"] {
        click_label(&mut runner, name);
    }

    assert!(is_empty_main(&runner));
    assert!(dialog.asked().is_empty() && dialog.export_asked().is_empty());
    assert!(!has_label(&runner, "描画関数がありません"));
}

// 台紙のない画面に出る台紙サイズのダイアログは、ウィンドウの真ん中にあり、ウィンドウの中に収まる。
#[test]
fn sheet_size_dialog_is_in_the_middle_of_the_empty_main_screen() {
    let dir = TempDir::new().unwrap();
    let mut runner = start(&dir);

    click_label(&mut runner, NEW_SHEET);

    let title = label_area(&runner, |label| label == SHEET_SIZE).expect("missing the title");
    let cancel = label_area(&runner, |label| label == CANCEL).expect("missing the cancel button");
    assert!((title.center().0 - WINDOW.0 / 2.).abs() < 1., "{title:?}");
    assert!(title.top > 0. && cancel.bottom() < WINDOW.1, "{cancel:?}");
}

// 台紙のない画面で「新規作成」を押すと、台紙サイズのダイアログが、メインの画面の上に出る。「キャンセル」を押すと、台紙のない画面に戻る。「作成」を押すと、台紙とオブジェクトパネルが出る。
#[test]
fn new_sheet_from_the_empty_main_screen_can_be_cancelled_or_made() {
    let dir = TempDir::new().unwrap();
    let mut runner = start(&dir);

    click_label(&mut runner, NEW_SHEET);
    assert!(has_label(&runner, SHEET_SIZE));
    assert!(!labelled_areas(&runner, "ツールバー").is_empty());

    click_label(&mut runner, CANCEL);
    assert!(is_empty_main(&runner));
    assert!(!has_label(&runner, SHEET_SIZE));

    click_label(&mut runner, NEW_SHEET);
    click_label(&mut runner, CREATE);
    assert!(has_sheet_size(&runner, 600, 400));
    assert_eq!(labelled_areas(&runner, PANEL).len(), 1);
}

// 台紙のない画面に出た台紙サイズのダイアログでEscキーを押すと、ダイアログが閉じ、台紙のない画面に戻る。
#[test]
fn escape_in_the_sheet_size_dialog_goes_back_to_the_empty_main_screen() {
    let dir = TempDir::new().unwrap();
    let mut runner = start(&dir);
    click_label(&mut runner, NEW_SHEET);
    assert!(has_label(&runner, SHEET_SIZE));

    press_escape(&mut runner);

    assert!(!has_label(&runner, SHEET_SIZE));
    assert!(is_empty_main(&runner));
}

// 台紙のない画面で「開く」を押し、保存したファイルを選ぶと、その台紙が出る。
#[test]
fn saved_file_is_opened_from_the_empty_main_screen() {
    let dir = TempDir::new().unwrap();
    let file = opening::saved_file(dir.path());
    let mut runner = start_with(&dir, &FakeDialog::opening(file));

    click_label(&mut runner, OPEN);

    assert_eq!(labelled_areas(&runner, PANEL).len(), 1);
    assert!(!sheet_area(&runner).width.is_nan());
}

// 台紙のない画面で開けなかったときは、台紙があるときと同じく、ツールバーのすぐ下に知らせが出る。画面は、台紙のないままである。
#[test]
fn file_that_cannot_be_opened_is_told_below_the_toolbar_without_a_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = start_with(&dir, &dialog);

    click_label(&mut runner, OPEN);

    assert!(is_empty_main(&runner));
    let message = label_area(&runner, |label| label == OPEN_FAILED).expect("missing the message");
    let toolbar = toolbar_area(&runner);
    assert!(
        (toolbar.bottom()..toolbar.bottom() + 40.).contains(&message.top),
        "{toolbar:?} {message:?}"
    );
}

// 開始画面を開かない設定で、開けないファイルを渡して起動すると、台紙のない画面に、開けなかった知らせが出る。
#[test]
fn file_given_at_the_launch_that_cannot_be_opened_is_told_on_the_empty_main_screen() {
    let dir = TempDir::new().unwrap();
    write_settings_without_the_start_screen(dir.path());

    let runner = start_opening(dir.path(), WINDOW, dir.path().join("missing.zine"));

    assert!(is_empty_main(&runner));
    assert!(has_label(&runner, OPEN_FAILED));
}

// 開始画面を開かない設定で、保存したファイルを渡して起動すると、そのファイルの台紙が出る。開始画面も、台紙のない画面も出ない。
#[test]
fn saved_file_given_at_the_launch_is_opened_without_the_start_screen() {
    let dir = TempDir::new().unwrap();
    let file = opening::saved_file(dir.path());
    write_settings_without_the_start_screen(dir.path());

    let runner = start_opening(dir.path(), WINDOW, file);

    assert!(!is_empty_main(&runner));
    assert!(!has_label(&runner, OPEN_SAVED));
    assert!(has_sheet_size(&runner, 300, 200));
    assert_eq!(labelled_areas(&runner, PANEL).len(), 1);
}

// 台紙のない画面の「ファイル」のメニューでは、「保存」と「別名で保存...」が押せない。クリックしても、保存先を尋ねない。
#[test]
fn save_items_of_the_file_menu_are_disabled_without_a_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = start_with(&dir, &dialog);
    click_label(&mut runner, FILE);

    for name in ["保存", "別名で保存..."] {
        let at = menu_item(&runner, name).center();
        assert!(is_disabled_at(&runner, at), "{name}");
        click(&mut runner, at);
    }
    for name in [
        "新規...",
        "開く...",
        "アプリの設定...",
        "このアプリについて",
        "終了",
    ] {
        let at = menu_item(&runner, name).center();
        assert!(!is_disabled_at(&runner, at), "{name}");
    }

    assert!(dialog.asked().is_empty());
}

fn press_item(runner: &mut TestingRunner, name: &str) {
    click_label(runner, FILE);
    let item = menu_item(runner, name);
    click(runner, item.center());
}

// 台紙のない画面の「ファイル」のメニューでは、「新規...」「開く...」「アプリの設定...」「このアプリについて」「終了」が、台紙があるときと同じに働く。
#[test]
fn items_that_need_no_sheet_work_in_the_file_menu_without_a_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let exits = Rc::new(Cell::new(0));
    let exit = AppExit::new({
        let exits = exits.clone();
        move || exits.set(exits.get() + 1)
    });
    let mut runner = start_empty(dir.path(), dialog.dialogs(), exit, None);

    press_item(&mut runner, "新規...");
    assert!(has_label(&runner, SHEET_SIZE));
    click_label(&mut runner, CANCEL);

    press_item(&mut runner, "開く...");
    assert_eq!(dialog.open_asked(), 1);

    press_item(&mut runner, "アプリの設定...");
    assert!(has_label(&runner, APP_SETTINGS));
    click_label(&mut runner, "閉じる");

    press_item(&mut runner, "このアプリについて");
    assert!(has_label(&runner, "(c) Hidekazu Kubota"));
    click_label(&mut runner, "OK");

    press_item(&mut runner, "終了");
    assert_eq!(exits.get(), 1);
}

// 台紙のない画面では、メニューバーの「保存」と「別名で保存...」は捨てられる。「新規...」は、台紙サイズのダイアログを出す。メニューバーがあるので、ウィンドウに「ファイル」のメニューはない。
#[test]
fn save_items_of_the_menu_bar_are_dropped_without_a_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = start_empty(
        dir.path(),
        dialog.dialogs(),
        AppExit::new(|| ()),
        Some(menu_bar.clone()),
    );
    assert!(!has_label(&runner, FILE));

    for command in [MenuCommand::Save, MenuCommand::SaveAs] {
        menu_bar.press(command);
        settle(&mut runner);
    }
    assert!(dialog.asked().is_empty());
    assert!(is_empty_main(&runner));

    menu_bar.press(MenuCommand::New);
    settle(&mut runner);
    assert!(has_label(&runner, SHEET_SIZE));
}

// 台紙のない画面では、保存、拡大、縮小、100%、ウィンドウに合わせるのショートカットのキーと、スペース、Delete、文字のキーを打っても、何も起きない。
#[test]
fn keys_do_nothing_without_a_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = start_with(&dir, &dialog);

    press_s(&mut runner, SHORTCUT_KEY);
    for character in ["+", "-", "0", "9", "v", "z"] {
        press_with_shortcut_key(&mut runner, character);
    }
    for key in [
        Key::Character(" ".to_owned()),
        Key::Named(NamedKey::Delete),
        Key::Character("a".to_owned()),
    ] {
        runner.press_key(key);
        settle(&mut runner);
    }

    assert!(is_empty_main(&runner));
    assert!(dialog.asked().is_empty());
}

// 台紙のない画面に画像ファイルを1枚ドロップすると、その画像の大きさの台紙ができ、オブジェクトパネルが出る。画像は背景画像になり、画像オブジェクトは増えない。
#[test]
fn image_dropped_on_the_empty_main_screen_becomes_the_sheet() {
    let dir = TempDir::new().unwrap();
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    let mut runner = start(&dir);

    drop_on_the_window(&mut runner, &[file]);

    assert!(has_sheet_size(&runner, 100, 100));
    assert_eq!(labelled_areas(&runner, PANEL).len(), 1);
    assert_eq!(items(&runner).len(), 0);
    let center = sheet_area(&runner).center();
    assert_eq!(painted_color(&mut runner, center), RED);
    assert!(button(&runner, "保存").is_enabled);
}

// 透けている画像をドロップしてできた台紙は、前回の背景色が紺でも、透けた所が白に見える。
#[test]
fn sheet_from_a_transparent_image_shows_white_behind_it() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("clear.png");
    image::RgbaImage::new(100, 100).save(&file).unwrap();
    let mut runner = start(&dir);

    drop_on_the_window(&mut runner, &[file]);

    let center = sheet_area(&runner).center();
    assert_eq!(painted_color(&mut runner, center), WHITE);
}

// 台紙のない画面に複数の画像ファイルを一度にドロップすると、1枚目が台紙になる。ほかの画像は使われない。
#[test]
fn first_of_several_images_dropped_on_the_empty_main_screen_becomes_the_sheet() {
    let dir = TempDir::new().unwrap();
    let first = plain_png(dir.path(), "first.png", 100, GREEN);
    let second = plain_png(dir.path(), "second.png", 50, RED);
    let mut runner = start(&dir);

    drop_on_the_window(&mut runner, &[first, second]);

    assert!(has_sheet_size(&runner, 100, 100));
    assert_eq!(items(&runner).len(), 0);
    let center = sheet_area(&runner).center();
    assert_eq!(painted_color(&mut runner, center), GREEN);
}

fn too_large() -> &'static str {
    tr(
        "画像が大きすぎるため、台紙にできません（一辺は16384pxまで）。",
        "The image is too large to be a sheet. Each side can be 16384px at most.",
    )
}

// 画像でないファイルを台紙のない画面にドロップしても、何も起きず、知らせも出ない。
#[test]
fn file_that_is_not_an_image_does_nothing_on_the_empty_main_screen() {
    let dir = TempDir::new().unwrap();
    let text = dir.path().join("sample.txt");
    fs::write(&text, "sample").unwrap();
    let mut runner = start(&dir);

    drop_on_the_window(&mut runner, &[text]);

    assert!(is_empty_main(&runner));
    assert!(!has_label(&runner, too_large()));
}

// 一辺が16384pxを超える画像を台紙のない画面にドロップすると、ツールバーのすぐ下に、大きすぎて台紙にできないという知らせが出る。台紙はできない。日本語でも英語でも同じである。
#[test]
fn image_too_large_for_a_sheet_is_told_below_the_toolbar_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let wide = png(dir.path(), "wide.png", 16385, 1);
        let mut runner = start(&dir);

        drop_on_the_window(&mut runner, &[wide]);

        assert!(is_empty_main(&runner));
        let message =
            label_area(&runner, |label| label == too_large()).expect("missing the message");
        let toolbar = toolbar_area(&runner);
        assert!(
            (toolbar.bottom()..toolbar.bottom() + 40.).contains(&message.top),
            "{toolbar:?} {message:?}"
        );
    });
}

// 大きすぎる画像の知らせは、「開く」を押すと消える。開くダイアログを取り消しても、戻らない。台紙になる画像をドロップしたときも消える。
#[test]
fn message_of_a_too_large_image_goes_away_at_the_next_operation() {
    let dir = TempDir::new().unwrap();
    let wide = png(dir.path(), "wide.png", 16385, 1);
    let small = plain_png(dir.path(), "small.png", 100, RED);
    let mut runner = start(&dir);
    drop_on_the_window(&mut runner, std::slice::from_ref(&wide));

    click_label(&mut runner, OPEN);
    assert!(!has_label(&runner, too_large()));

    drop_on_the_window(&mut runner, &[wide]);
    assert!(has_label(&runner, too_large()));
    drop_on_the_window(&mut runner, &[small]);
    assert!(has_sheet_size(&runner, 100, 100));
    assert!(!has_label(&runner, too_large()));
}

// アプリの設定、台紙サイズ、OSのファイルのダイアログが出ている間に、台紙のない画面に画像ファイルをドロップしても、何も起きない。
#[test]
fn image_dropped_under_a_dialog_without_a_sheet_does_nothing() {
    let dir = TempDir::new().unwrap();
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    let dialog = FakeDialog::default();
    dialog.hold_open(true);
    let shows: [fn(&mut TestingRunner); 3] = [
        |runner| press_item(runner, "アプリの設定..."),
        |runner| click_label(runner, NEW_SHEET),
        |runner| click_label(runner, OPEN),
    ];
    for show in shows {
        let mut runner = start_with(&dir, &dialog);
        show(&mut runner);

        drop_on_the_window(&mut runner, std::slice::from_ref(&file));

        assert!(is_empty_main(&runner));
        assert!(!has_sheet_size(&runner, 100, 100));
    }
}

// 画像のドロップが、描き直す前に2回まとめて届いても、止まらない。1回目の画像が台紙になり、2回目の画像は画像オブジェクトになる。
#[test]
fn second_drop_before_a_redraw_is_added_to_the_sheet_of_the_first() {
    let dir = TempDir::new().unwrap();
    let first = plain_png(dir.path(), "first.png", 100, GREEN);
    let second = plain_png(dir.path(), "second.png", 50, RED);
    let mut runner = start_empty(dir.path(), cancelled_dialogs(), AppExit::new(|| ()), None);
    let drops = [first, second]
        .into_iter()
        .map(|file| PlatformEvent::File {
            name: FileEventName::FileDrop,
            cursor: (f64::from(MIDDLE.0), f64::from(MIDDLE.1)).into(),
            file_paths: vec![file],
        })
        .collect();

    super::sheet_size_dialog::send_in_one_batch(&mut runner, drops);
    settle(&mut runner);

    assert!(has_sheet_size(&runner, 100, 100));
    assert_eq!(items(&runner).len(), 1);
}

// 台紙のない画面に出た台紙サイズのダイアログでも、規定値の一覧はキーで使える。Enterで開くと先頭の行にフォーカスがあり、↓で次の行へ移る。行でTabを押すと、一覧が閉じ、フォーカスはボタンに残る。もう一度開き、↓とEnterで選ぶと、その規定値がボタンに出て、フォーカスはボタンに戻る。
#[test]
fn preset_list_works_by_keys_over_the_empty_main_screen() {
    let dir = TempDir::new().unwrap();
    let mut runner = start(&dir);
    click_label(&mut runner, NEW_SHEET);
    navigate_with_the_keyboard(&runner);
    tab_to_the_presets(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    assert_eq!(keyboard::focused_name(&mut runner).as_deref(), Some(A4));
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowDown));
    assert_eq!(
        keyboard::focused_name(&mut runner).as_deref(),
        Some(POSTCARD)
    );
    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    assert!(role_areas(&runner, AccessibilityRole::ListBoxOption).is_empty());

    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowDown));
    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));

    assert!(role_areas(&runner, AccessibilityRole::ListBoxOption).is_empty());
    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    assert_eq!(
        keyboard::focused_name(&mut runner).as_deref(),
        Some(POSTCARD)
    );
}
