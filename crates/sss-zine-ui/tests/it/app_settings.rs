use std::{
    cell::RefCell,
    io,
    path::{Path, PathBuf},
    rc::Rc,
};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_infra::Infra;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::format_dialog::{choice, press_choice, press_escape};
use super::language::{in_each_language, tr};
use super::leaving::has_label;
use super::resizing::{assert_changed, drag_handle, show_image};
use super::selection::frame_areas;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, show_sheet, show_sheet_with_infra,
    show_sheet_with_menu_bar, start_with_menu_bar,
};
use super::text::{add_sample_text, click, items};
use super::typing::type_characters;
use super::waiting::settle;

const FILE: &str = "ファイル";
const APP_SETTINGS_ITEM: &str = "アプリの設定...";
const TITLE: &str = "アプリの設定";
const CLOSE: &str = "閉じる";
const DRAWING_FUNCTIONS_FOLDER: &str = "描画関数フォルダーを開く";
const RESTART_NOTE: &str = "追加した描画関数を反映させるには、アプリの再起動が必要です。";
const FOLDER_FAILED: &str = "描画関数フォルダーを開けませんでした。";
const START_SCREEN: &str = "起動時に開始画面を開く";
const SHEET_SETTINGS: &str = "設定";
const SHEET_SETTINGS_TITLE: &str = "台紙の設定";
const SHEET_SIZE: &str = "台紙サイズ";
const WINDOW: (f32, f32) = (1024., 768.);
const CORNER: &str = "右下のハンドル";

fn press_label(runner: &mut TestingRunner, text: &str) {
    let area = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"));
    click(runner, area.center());
}

fn open_app_settings(runner: &mut TestingRunner) {
    press_label(runner, tr(FILE, "File"));
    press_label(runner, tr(APP_SETTINGS_ITEM, "App settings..."));
}

fn dialog_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::Dialog)
                .then(|| area_of(&node))
        })
        .expect("missing the dialog")
}

fn area_of_label(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |label| label == text).unwrap_or_else(|| panic!("missing label: {text}"))
}

fn inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

fn show_sheet_opening_folders(
    settings_dir: &Path,
    answer: fn() -> io::Result<()>,
) -> (TestingRunner, Rc<RefCell<Vec<PathBuf>>>) {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&opened);
    let infra = Infra::with_folder_opener(settings_dir, move |folder: &Path| {
        log.borrow_mut().push(folder.to_owned());
        answer()
    });
    (show_sheet_with_infra(settings_dir, infra), opened)
}

fn item_names(runner: &TestingRunner) -> Vec<String> {
    items(runner).into_iter().map(|item| item.name).collect()
}

fn press_in_menu_bar(runner: &mut TestingRunner, menu_bar: &MenuBar, command: MenuCommand) {
    menu_bar.press(command);
    settle(runner);
}

// ファイルメニューの「アプリの設定...」を押すと、アプリの設定のダイアログが出る。「閉じる」を押すと、ダイアログが閉じる。Escでも閉じる。
#[test]
fn app_settings_item_shows_the_dialog_and_close_or_escape_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

    open_app_settings(&mut runner);

    assert!(has_label(&runner, TITLE));

    press_label(&mut runner, CLOSE);
    assert!(!has_label(&runner, TITLE));

    open_app_settings(&mut runner);
    assert!(has_label(&runner, TITLE));
    press_escape(&mut runner);
    assert!(!has_label(&runner, TITLE));
}

// テキストオブジェクトを選んだままアプリの設定のダイアログを出し、文字を打っても、テキストオブジェクトの文字は変わらない。
#[test]
fn app_settings_dialog_keeps_the_typing_from_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let before = item_names(&runner);
    open_app_settings(&mut runner);

    type_characters(&mut runner, "x");

    assert_eq!(item_names(&runner), before);
}

// メニューバーの「設定...」の項目で、台紙を作る前でも、アプリの設定のダイアログが出る。ダイアログが出ている間、メニューバーの「新規...」は捨てられる。
#[test]
fn app_settings_item_of_the_menu_bar_shows_the_dialog_before_the_sheet() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = start_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );

    press_in_menu_bar(&mut runner, &menu_bar, MenuCommand::AppSettings);

    assert!(has_label(&runner, TITLE));
    press_in_menu_bar(&mut runner, &menu_bar, MenuCommand::New);
    assert!(!has_label(&runner, SHEET_SIZE));

    press_label(&mut runner, CLOSE);
    assert!(!has_label(&runner, TITLE));
    press_in_menu_bar(&mut runner, &menu_bar, MenuCommand::New);
    assert!(has_label(&runner, SHEET_SIZE));
}

// 台紙の設定のダイアログが出ている間、メニューバーの「設定...」の項目は捨てられる。
#[test]
fn app_settings_item_of_the_menu_bar_is_dropped_while_the_sheet_settings_are_shown() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    press_label(&mut runner, SHEET_SETTINGS);
    assert!(has_label(&runner, SHEET_SETTINGS_TITLE));

    press_in_menu_bar(&mut runner, &menu_bar, MenuCommand::AppSettings);

    assert!(!has_label(&runner, TITLE));
}

// アプリの設定のダイアログが出ている間、ハンドルをドラッグしても、画像のサイズは変わらない。
#[test]
fn app_settings_dialog_keeps_the_drag_from_the_handle_of_the_image() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);
    let before = frame_areas(&runner)[0];
    open_app_settings(&mut runner);

    drag_handle(&mut runner, CORNER, (40., 10.));

    assert!(has_label(&runner, TITLE));
    press_label(&mut runner, CLOSE);
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 0., 0.), CORNER);
}

// アプリの設定のダイアログは、項目ごとに、操作する部品の下にその説明を置く。項目は、上から「描画関数フォルダーを開く」のボタンと「追加した描画関数を反映させるには、アプリの再起動が必要です。」、「English」と「日本語」の言語の選択と「画面の言語を選んでください。」、「起動時に開始画面を開く」のチェックボックスの順に並ぶ。どれもダイアログの中にある。日本語でも英語でも同じである。
#[test]
fn app_settings_dialog_puts_each_description_under_its_control_in_each_language() {
    in_each_language(check_the_order_of_the_app_settings);
}

fn check_the_order_of_the_app_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

    open_app_settings(&mut runner);

    let dialog = dialog_area(&runner);
    let button = area_of_label(
        &runner,
        tr(
            DRAWING_FUNCTIONS_FOLDER,
            "Open the drawing functions folder",
        ),
    );
    let restart_note = area_of_label(
        &runner,
        tr(
            RESTART_NOTE,
            "Restart the app to use the drawing functions that you added.",
        ),
    );
    let english = choice(&runner, "English")
        .expect("missing the language choice")
        .area;
    let language_note = area_of_label(
        &runner,
        tr(
            "画面の言語を選んでください。",
            "Choose the language of the app.",
        ),
    );
    let start_screen = choice(
        &runner,
        tr(START_SCREEN, "Show the start screen at startup"),
    )
    .expect("missing the start screen check box")
    .area;
    let order = [button, restart_note, english, language_note, start_screen];
    for pair in order.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top, "{pair:?}");
    }
    for area in order {
        assert!(inside(dialog, area), "{dialog:?} {area:?}");
    }
}

// 「描画関数フォルダーを開く」を押すと、設定のフォルダーの下のdrawing-functionsのフォルダーが作られ、1度だけ開かれる。
#[test]
fn drawing_functions_folder_button_opens_the_folder_once() {
    let dir = TempDir::new().unwrap();
    let (mut runner, opened) = show_sheet_opening_folders(dir.path(), || Ok(()));
    open_app_settings(&mut runner);

    press_label(&mut runner, DRAWING_FUNCTIONS_FOLDER);

    let folder = dir.path().join("drawing-functions");
    assert!(folder.is_dir());
    assert_eq!(*opened.borrow(), [folder]);
}

// 描画関数のフォルダーを開けなかったときは、アプリは落ちず、ダイアログの中に「描画関数フォルダーを開けませんでした。」が出る。押す前と、開けたときは出ない。
#[test]
fn failure_to_open_the_drawing_functions_folder_is_told_in_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_sheet_opening_folders(dir.path(), || Ok(()));
    open_app_settings(&mut runner);
    press_label(&mut runner, DRAWING_FUNCTIONS_FOLDER);
    assert!(!has_label(&runner, FOLDER_FAILED));

    let dir = TempDir::new().unwrap();
    let (mut runner, opened) =
        show_sheet_opening_folders(dir.path(), || Err(io::Error::other("sample")));
    open_app_settings(&mut runner);
    assert!(!has_label(&runner, FOLDER_FAILED));

    press_label(&mut runner, DRAWING_FUNCTIONS_FOLDER);

    assert_eq!(opened.borrow().len(), 1);
    let message = area_of_label(&runner, FOLDER_FAILED);
    let dialog = dialog_area(&runner);
    assert!(inside(dialog, message), "{dialog:?} {message:?}");
}

// アプリの設定のダイアログでは、設定の説明の文の欄が、どれもダイアログの左右の余白の間いっぱいに広がる。欄が文の幅のままだと、文は右へずれる。日本語でも英語でも同じである。
#[test]
fn notes_of_the_app_settings_span_the_dialog_between_its_margins_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
        open_app_settings(&mut runner);

        let dialog = dialog_area(&runner);
        let notes = [
            tr(
                RESTART_NOTE,
                "Restart the app to use the drawing functions that you added.",
            ),
            tr(
                "画面の言語を選んでください。",
                "Choose the language of the app.",
            ),
        ];
        for note in notes {
            let area = area_of_label(&runner, note);
            let left_margin = area.left - dialog.left;
            let right_margin = dialog.right() - area.right();
            assert!(
                (left_margin - right_margin).abs() < 1. && left_margin < 40.,
                "{note}: {area:?} {dialog:?}"
            );
        }
    });
}

fn shows_start_screen(runner: &TestingRunner) -> bool {
    choice(runner, START_SCREEN)
        .expect("missing the start screen check box")
        .is_selected
}

// アプリの設定の「起動時に開始画面を開く」には、初めはチェックが付いている。押すと外れ、設定のファイルにすぐに書かれる。ダイアログは残る。もう一度押すと、チェックが付き、書かれる。
#[test]
fn start_screen_check_box_of_the_app_settings_is_written_at_once() {
    let dir = TempDir::new().unwrap();
    let settings = dir.path().join("settings.json");
    let written = || std::fs::read_to_string(&settings).unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    open_app_settings(&mut runner);
    assert!(shows_start_screen(&runner));

    press_choice(&mut runner, START_SCREEN);

    assert!(!shows_start_screen(&runner));
    assert!(has_label(&runner, TITLE));
    assert!(written().contains(r#""shows_start_screen": false"#));

    press_choice(&mut runner, START_SCREEN);

    assert!(shows_start_screen(&runner));
    assert!(written().contains(r#""shows_start_screen": true"#));
}

// 開始画面のチェックを外してから、メニューバーの「設定...」でアプリの設定を出すと、「起動時に開始画面を開く」のチェックも外れている。ここで付けると、開始画面のチェックも付く。
#[test]
fn start_screen_check_boxes_of_the_two_dialogs_agree() {
    const THIS_START_SCREEN: &str = "起動時にこの開始画面を開く";
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = start_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    press_choice(&mut runner, THIS_START_SCREEN);

    press_in_menu_bar(&mut runner, &menu_bar, MenuCommand::AppSettings);
    assert!(!shows_start_screen(&runner));

    press_choice(&mut runner, START_SCREEN);
    press_label(&mut runner, CLOSE);

    let check_box = choice(&runner, THIS_START_SCREEN).expect("missing the check box");
    assert!(check_box.is_selected);
}
