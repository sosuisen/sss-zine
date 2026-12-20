use std::{
    cell::RefCell,
    fs, io,
    path::{Path, PathBuf},
    rc::Rc,
};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_infra::Infra;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::drawing_resizing::show_drawing_of_a_missing_plugin;
use super::format_dialog::{choice, press_choice, press_escape, settings_text};
use super::language::{in_each_language, tr};
use super::leaving::has_label;
use super::resizing::{assert_changed, drag_handle, show_image};
use super::selection::frame_areas;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, send_shift, show_sheet, show_sheet_with_infra,
    show_sheet_with_menu_bar, start_new_sheet, start_with_menu_bar,
};
use super::text::{add_sample_text, add_sample_text_without_its_dialog, click, items};
use super::typing::type_characters;
use super::waiting::settle;

const FILE: &str = "ファイル";
const APP_SETTINGS_ITEM: &str = "アプリの設定...";
const TITLE: &str = "アプリの設定";
const SHIFT_KEEPS_RATIO: &str = "Shiftキーで縦横の比を保つ";
const CLOSE: &str = "閉じる";
const KEEPS_WITHOUT_SHIFT: &str =
    "画像の四隅のハンドルは、Shiftキーを押している間だけ、縦横の比を保ちません。";
const DRAWING_FUNCTIONS_FOLDER: &str = "描画関数フォルダーを開く";
const RESTART_NOTE: &str = "追加した描画関数を反映させるには、アプリの再起動が必要です。";
const FOLDER_FAILED: &str = "描画関数フォルダーを開けませんでした。";
const CREATE: &str = "作成";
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

fn keeps_ratio_with_shift(runner: &TestingRunner) -> bool {
    choice(runner, SHIFT_KEEPS_RATIO)
        .expect("missing the check box")
        .is_selected
}

fn item_names(runner: &TestingRunner) -> Vec<String> {
    items(runner).into_iter().map(|item| item.name).collect()
}

fn press_in_menu_bar(runner: &mut TestingRunner, menu_bar: &MenuBar, command: MenuCommand) {
    menu_bar.press(command);
    settle(runner);
}

// ファイルメニューの「アプリの設定...」を押すと、アプリの設定のダイアログが出る。「Shiftキーで縦横の比を保つ」のチェックボックスがあり、既定ではオフである。「閉じる」を押すと、ダイアログが閉じる。Escでも閉じる。
#[test]
fn app_settings_item_shows_the_dialog_and_close_or_escape_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

    open_app_settings(&mut runner);

    assert!(has_label(&runner, TITLE));
    assert!(!keeps_ratio_with_shift(&runner));

    press_label(&mut runner, CLOSE);
    assert!(!has_label(&runner, TITLE));

    open_app_settings(&mut runner);
    assert!(has_label(&runner, TITLE));
    press_escape(&mut runner);
    assert!(!has_label(&runner, TITLE));
}

// 「Shiftキーで縦横の比を保つ」をオンにすると、画像の角のハンドルは、Shiftを押さないときに比を保たず、Shiftを押している間は比を保つ。100px×100pxの画像の右下のハンドルを、右へ40px、下へ10px動かすと、140px×110pxになる。次に、Shiftを押して右へ14px動かすと、比を保って154px×121pxになる。
#[test]
fn turned_on_setting_swaps_what_shift_does_to_a_corner_handle() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);
    open_app_settings(&mut runner);

    press_choice(&mut runner, SHIFT_KEEPS_RATIO);

    assert!(keeps_ratio_with_shift(&runner));
    press_label(&mut runner, CLOSE);
    let before = frame_areas(&runner)[0];
    drag_handle(&mut runner, CORNER, (40., 10.));
    let free = frame_areas(&runner)[0];
    assert_changed(free, before, (0., 0., 40., 10.), CORNER);

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, CORNER, (14., 0.));
    assert_changed(frame_areas(&runner)[0], free, (0., 0., 14., 11.), CORNER);
}

// 「Shiftキーで縦横の比を保つ」をオンにすると、描画オブジェクトの角のハンドルも、画像と同じく、Shiftを押さないときに比を保たず、Shiftを押している間は比を保つ。100px×60pxの枠の右下のハンドルを、右へ40px、下へ10px動かすと、140px×70pxになる。次に、Shiftを押して右へ14px動かすと、比を保って154px×77pxになる。
#[test]
fn turned_on_setting_swaps_what_shift_does_to_a_corner_handle_of_a_drawing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_drawing_of_a_missing_plugin(&dir);
    open_app_settings(&mut runner);
    press_choice(&mut runner, SHIFT_KEEPS_RATIO);
    press_label(&mut runner, CLOSE);
    let before = frame_areas(&runner)[0];

    drag_handle(&mut runner, CORNER, (40., 10.));
    let free = frame_areas(&runner)[0];
    assert_changed(free, before, (0., 0., 40., 10.), CORNER);

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, CORNER, (14., 0.));
    assert_changed(frame_areas(&runner)[0], free, (0., 0., 14., 7.), CORNER);
}

// チェックボックスを押すたびに、設定のファイルに、その値が書かれる。
#[test]
fn pressed_check_box_is_written_to_the_settings_file() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    open_app_settings(&mut runner);

    press_choice(&mut runner, SHIFT_KEEPS_RATIO);
    let settings = settings_text(&dir);
    assert!(
        settings.contains(r#""shift_keeps_ratio": true"#),
        "{settings}"
    );

    press_choice(&mut runner, SHIFT_KEEPS_RATIO);
    let settings = settings_text(&dir);
    assert!(
        settings.contains(r#""shift_keeps_ratio": false"#),
        "{settings}"
    );
    assert!(!keeps_ratio_with_shift(&runner));
}

// 設定のファイルでオンになっていると、起動したときから、チェックボックスはオンである。
#[test]
fn setting_turned_on_in_the_settings_file_is_on_after_the_launch() {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("settings.json"),
        r#"{"sheet_width": 600, "sheet_height": 400, "shift_keeps_ratio": true}"#,
    )
    .unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    press_label(&mut runner, CREATE);

    open_app_settings(&mut runner);

    assert!(keeps_ratio_with_shift(&runner));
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

// 「Shiftキーで縦横の比を保つ」をオンにしても、テキストオブジェクトの角のハンドルは、Shiftを押していても押していなくても、比を保たない。右下のハンドルを、右へ40px、下へ10px動かすと、幅が40px、高さが10px増える。
#[test]
fn turned_on_setting_does_not_change_the_corner_handle_of_a_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    open_app_settings(&mut runner);
    press_choice(&mut runner, SHIFT_KEEPS_RATIO);
    press_label(&mut runner, CLOSE);

    let before = frame_areas(&runner)[0];
    drag_handle(&mut runner, CORNER, (40., 10.));
    let after = frame_areas(&runner)[0];
    assert_changed(after, before, (0., 0., 40., 10.), CORNER);

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, CORNER, (40., 10.));
    assert_changed(frame_areas(&runner)[0], after, (0., 0., 40., 10.), CORNER);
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

// アプリの設定のダイアログは、項目ごとに、操作する部品の下にその説明を置く。項目は、上から「Shiftキーで縦横の比を保つ」のチェックボックスと説明、「描画関数フォルダーを開く」のボタンと「追加した描画関数を反映させるには、アプリの再起動が必要です。」、「English」と「日本語」の言語の選択と「画面の言語を選んでください。」の順に並ぶ。どれもダイアログの中にある。日本語でも英語でも同じである。
#[test]
fn app_settings_dialog_puts_each_description_under_its_control_in_each_language() {
    in_each_language(check_the_order_of_the_app_settings);
}

fn check_the_order_of_the_app_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

    open_app_settings(&mut runner);

    let dialog = dialog_area(&runner);
    let check_box = choice(&runner, tr(SHIFT_KEEPS_RATIO, "Keep the ratio with Shift"))
        .expect("missing the check box")
        .area;
    let shift_note = area_of_label(
        &runner,
        tr(
            KEEPS_WITHOUT_SHIFT,
            "The corner handles of an image keep its ratio. While Shift is held, they do not.",
        ),
    );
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
    let order = [
        check_box,
        shift_note,
        button,
        restart_note,
        english,
        language_note,
    ];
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
                KEEPS_WITHOUT_SHIFT,
                "The corner handles of an image keep its ratio. While Shift is held, they do not.",
            ),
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

fn svg_areas_inside(runner: &TestingRunner, outer: Area) -> Vec<Area> {
    runner
        .find_many(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::SvgRoot)
                .then(|| area_of(&node))
        })
        .into_iter()
        .filter(|area| inside(outer, *area))
        .collect()
}

// 「Shiftキーで縦横の比を保つ」は、チェックボックスである。文字の左に四角い枠があり、オンのときだけ、枠の中にチェックの印が出る。日本語でも英語でも同じである。
#[test]
fn shift_setting_is_a_box_before_its_text_with_a_mark_only_when_on_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
        open_app_settings(&mut runner);
        let name = tr(SHIFT_KEEPS_RATIO, "Keep the ratio with Shift");

        let control = choice(&runner, name).expect("missing the check box").area;
        let text = area_of_label(&runner, name);
        let boxes: Vec<Area> = runner
            .find_many(|node, element| Rect::try_downcast(element).map(|_| area_of(&node)))
            .into_iter()
            .filter(|area| {
                inside(control, *area)
                    && area.width == area.height
                    && area.width >= 12.
                    && area.right() <= text.left
            })
            .collect();
        assert_eq!(boxes.len(), 1, "{boxes:?}");
        assert!(svg_areas_inside(&runner, boxes[0]).is_empty());

        press_choice(&mut runner, name);

        assert_eq!(svg_areas_inside(&runner, boxes[0]).len(), 1);
        assert!(
            choice(&runner, name)
                .expect("missing the check box")
                .is_selected
        );
    });
}
