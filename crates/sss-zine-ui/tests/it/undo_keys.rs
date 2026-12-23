use std::{thread, time::Duration};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{MenuBar, MenuCommand};
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::angle_field::OPACITY;
use super::background_image::is_disabled;
use super::color_panel::{TEXT_COLOR, button_area, panel_area, type_in_panel};
use super::dragging::{drag, point};
use super::drawing_menu::open_menu;
use super::format_spacing::input;
use super::leaving::{has_question, press_discard, press_new_sheet, press_open, press_quit};
use super::modal_input::{ABOUT, press_menu, with_menu_bar};
use super::object_opacity::{Kind, file_with_look, opened};
use super::resizing::drag_handle;
use super::saving::{FakeDialog, press_save, show};
use super::selection::{click_item, frame_areas};
use super::sheet_view::{Area, assert_near, label_area, press_label, sheet_area};
use super::size_fields::width_name;
use super::text::{add_sample_text_without_its_dialog, click, items, text_areas};
use super::typing::{compose, shown_texts, type_characters};
use super::waiting::settle;

const SAVE: &str = "保存";
const CREATE: &str = "作成";
const HANDLE: &str = "右下のハンドル";

pub(super) fn key(runner: &mut TestingRunner, letter: &str, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(letter.to_owned()),
        code: Code::Unidentified,
        modifiers,
    });
    settle(runner);
}

pub(super) fn undo(runner: &mut TestingRunner) {
    key(runner, "z", SHORTCUT_KEY);
}

pub(super) fn redo(runner: &mut TestingRunner) {
    key(runner, "Z", SHORTCUT_KEY | Modifiers::SHIFT);
}

fn image_selected(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    let file = file_with_look(dir.path(), Kind::Image, r#""opacity": 100"#);
    let mut runner = opened(dir, file, dialog);
    click_item(&mut runner, 0);
    runner
}

fn with_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show(dir, &FakeDialog::default());
    add_sample_text_without_its_dialog(&mut runner);
    settle(&mut runner);
    runner
}

fn type_apart(runner: &mut TestingRunner, characters: &str) {
    for character in characters.chars() {
        thread::sleep(Duration::from_millis(30));
        type_characters(runner, &character.to_string());
    }
    settle(runner);
}

fn characters(runner: &TestingRunner) -> String {
    shown_texts(runner)[0].characters.clone()
}

fn move_by(runner: &mut TestingRunner, by: (f32, f32)) {
    let frame = frame_areas(runner)[0];
    let from = if text_areas(runner).is_empty() {
        frame.center()
    } else {
        (frame.left + frame.width / 4., frame.top - 4.)
    };
    drag(runner, from, (from.0 + by.0, from.1 + by.1));
    settle(runner);
    assert_near(frame_areas(runner)[0].left, frame.left + by.0);
}

fn assert_frame(runner: &TestingRunner, expected: Area) {
    let frames = frame_areas(runner);
    assert_eq!(frames.len(), 1);
    assert_near(frames[0].left, expected.left);
    assert_near(frames[0].top, expected.top);
    assert_near(frames[0].width, expected.width);
    assert_near(frames[0].height, expected.height);
}

// 画像をドラッグして取り消すと、元の場所に戻り、選択されたままである。やり直すと、動いた場所に戻る。1回のドラッグが、取り消しの1回である。
#[test]
fn undo_moves_a_dragged_image_back_and_redo_moves_it_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let first = frame_areas(&runner)[0];
    move_by(&mut runner, (30., 20.));
    let second = frame_areas(&runner)[0];
    move_by(&mut runner, (30., 20.));
    let third = frame_areas(&runner)[0];
    assert_near(third.left, first.left + 60.);

    undo(&mut runner);
    assert_frame(&runner, second);
    undo(&mut runner);
    assert_frame(&runner, first);
    assert!(items(&runner)[0].is_selected);
    redo(&mut runner);
    assert_frame(&runner, second);
    redo(&mut runner);
    assert_frame(&runner, third);
}

// WindowsとLinuxでは、CtrlとYも、やり直しである。macOSでは、CmdとYは、何もしない。
#[test]
fn y_with_the_shortcut_key_redoes_except_on_macos() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let before = frame_areas(&runner)[0];
    move_by(&mut runner, (30., 20.));
    let after = frame_areas(&runner)[0];
    undo(&mut runner);

    key(&mut runner, "y", SHORTCUT_KEY);

    let expected = if cfg!(target_os = "macos") {
        before
    } else {
        after
    };
    assert_frame(&runner, expected);
}

// ショートカットのキーのないZとYと、CtrlとShiftとYと、ほかの字は、取り消しもやり直しもしない。
#[test]
fn other_keys_neither_undo_nor_redo() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    move_by(&mut runner, (30., 20.));
    let second = frame_areas(&runner)[0];
    move_by(&mut runner, (30., 20.));
    undo(&mut runner);
    assert_frame(&runner, second);

    for (letter, modifiers) in [
        ("z", Modifiers::empty()),
        ("y", Modifiers::empty()),
        ("y", SHORTCUT_KEY | Modifiers::SHIFT),
        ("x", SHORTCUT_KEY),
    ] {
        key(&mut runner, letter, modifiers);
        assert_frame(&runner, second);
    }
}

// Deleteで消したオブジェクトは、取り消すと、選択された状態で戻る。
#[test]
fn undo_brings_back_a_deleted_object_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    runner.press_key(Key::Named(NamedKey::Delete));
    settle(&mut runner);
    assert_eq!(items(&runner).len(), 1);

    undo(&mut runner);

    assert_eq!(items(&runner).len(), 2);
    assert!(items(&runner)[0].is_selected);
}

// テキストに文字を打ってから、ほかの場所をクリックして選択を外すと、取り消しの1回で、その編集の全体が消える。
#[test]
fn undo_after_leaving_a_text_removes_the_whole_edit() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    let inside = text_areas(&runner)[0].center();
    let sheet = sheet_area(&runner);
    let outside = (sheet.left + 5., sheet.bottom() - 5.);
    click(&mut runner, outside);
    click(&mut runner, inside);
    type_apart(&mut runner, "abc");
    click(&mut runner, outside);
    assert!(frame_areas(&runner).is_empty());

    undo(&mut runner);

    assert_eq!(characters(&runner), "テキスト");
}

// テキストの中での取り消しは、最後に打った文字だけを消す。やり直すと、その文字が戻る。CtrlとShiftとZは、テキストの中でも、やり直しである。1回のキーで、2回は取り消さない。
#[test]
fn undo_inside_a_text_removes_only_the_last_character() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    type_apart(&mut runner, "abc");

    undo(&mut runner);
    assert_eq!(characters(&runner), "テキストab");
    undo(&mut runner);
    assert_eq!(characters(&runner), "テキストa");
    redo(&mut runner);
    assert_eq!(characters(&runner), "テキストab");
    redo(&mut runner);
    assert_eq!(characters(&runner), "テキストabc");
}

// テキストの中の文字をすべて取り消してから、もう一度取り消すと、テキストの前の操作（テキストの追加）が取り消される。やり直すと、テキストの追加が戻る。
#[test]
fn undo_after_the_first_character_undoes_the_step_before() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    super::text::press_add_text(&mut runner);
    type_apart(&mut runner, "a");
    undo(&mut runner);
    assert_eq!(characters(&runner), "");

    undo(&mut runner);
    assert!(items(&runner).is_empty());

    redo(&mut runner);
    assert_eq!(items(&runner).len(), 1);
    assert_eq!(characters(&runner), "");
}

// キャレットが出ているテキストを動かしてから取り消すと、テキストは元の場所に戻る。文字は変わらない。次の取り消しは、動かす前に打った文字の編集を、まとめて消す。
#[test]
fn undo_with_a_caret_moves_a_moved_text_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    let before = frame_areas(&runner)[0];
    move_by(&mut runner, (20., 30.));
    assert!(shown_texts(&runner)[0].cursor.is_some());

    undo(&mut runner);
    assert_frame(&runner, before);
    assert_eq!(characters(&runner), "テキスト");

    undo(&mut runner);
    assert_eq!(characters(&runner), "");
}

// 打つ、動かす、打つの順に操作すると、取り消しは、その逆の順に戻す。テキストの文字の取り消しは、動かす前の文字まで進まない。やり直しは、元の順に進む。
#[test]
fn undo_and_redo_go_through_typing_and_moving_in_order() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    let before = frame_areas(&runner)[0];
    move_by(&mut runner, (20., 30.));
    let after = frame_areas(&runner)[0];
    type_apart(&mut runner, "b");
    assert_eq!(characters(&runner), "テキストb");

    undo(&mut runner);
    assert_eq!(characters(&runner), "テキスト");
    assert_frame(&runner, after);
    undo(&mut runner);
    assert_eq!(characters(&runner), "テキスト");
    assert_frame(&runner, before);
    undo(&mut runner);
    assert_eq!(characters(&runner), "");

    redo(&mut runner);
    assert_eq!(characters(&runner), "テキスト");
    assert_frame(&runner, before);
    redo(&mut runner);
    assert_frame(&runner, after);
    assert_eq!(characters(&runner), "テキスト");
}

// 動かしてから打った文字を、文字と移動の順に取り消すと、やり直しは、移動、文字の順に戻す。文字のやり直しが残っていても、後に取り消した移動が先である。
#[test]
fn redo_brings_back_the_move_before_the_character_typed_after_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    let before = frame_areas(&runner)[0];
    move_by(&mut runner, (20., 30.));
    let after = frame_areas(&runner)[0];
    type_apart(&mut runner, "b");
    undo(&mut runner);
    undo(&mut runner);
    assert_frame(&runner, before);
    assert_eq!(characters(&runner), "テキスト");

    redo(&mut runner);
    assert_frame(&runner, after);
    assert_eq!(characters(&runner), "テキスト");
    redo(&mut runner);
    assert_eq!(characters(&runner), "テキストb");
}

// 文字を打ってから、パネルの項目をクリックしてキャレットを隠すと、取り消しは、文字ずつではなく、打った文字の編集をまとめて消す。
#[test]
fn undo_with_a_hidden_caret_removes_the_whole_edit() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    type_apart(&mut runner, "ab");
    click_item(&mut runner, 0);
    assert_eq!(shown_texts(&runner)[0].cursor, None);

    undo(&mut runner);

    assert_eq!(characters(&runner), "");
}

// 取り消しでテキストの文字が替わると、キャレットは末尾に出て、続けて文字を打てる。
#[test]
fn typing_goes_on_after_undo_changed_the_edited_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    move_by(&mut runner, (20., 30.));
    type_apart(&mut runner, "bc");
    move_by(&mut runner, (20., 30.));
    undo(&mut runner);

    undo(&mut runner);
    assert_eq!(characters(&runner), "テキスト");
    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));
    type_apart(&mut runner, "d");

    assert_eq!(characters(&runner), "テキストd");
}

// 入力欄にフォーカスがある間の取り消しは、欄の文字だけを戻す。オブジェクトの移動は、取り消さない。文字を打った後の欄でも、打つ前の欄でも、同じである。
#[test]
fn undo_in_a_field_does_not_undo_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    move_by(&mut runner, (30., 20.));
    let moved = frame_areas(&runner)[0];

    for name in [width_name(), OPACITY] {
        let before = input(&runner, name).text;
        super::format_spacing::focus(&mut runner, name);
        undo(&mut runner);
        assert_frame(&runner, moved);
        thread::sleep(Duration::from_millis(30));
        type_characters(&mut runner, "0");
        assert_ne!(input(&runner, name).text, before, "{name}");
        undo(&mut runner);
        assert_eq!(input(&runner, name).text, before, "{name}");
        assert_frame(&runner, moved);
    }
}

fn check_undo_and_redo_in_the_field(runner: &mut TestingRunner, name: &str) {
    let before = input(runner, name).text;
    super::format_spacing::focus(runner, name);
    runner.press_key(Key::Named(NamedKey::End));
    thread::sleep(Duration::from_millis(30));
    runner.press_key(Key::Named(NamedKey::Backspace));
    settle(runner);
    let after = input(runner, name).text;
    assert_ne!(after, before, "{name}");

    undo(runner);
    assert_eq!(input(runner, name).text, before, "{name}");
    redo(runner);
    assert_eq!(input(runner, name).text, after, "{name}");
    key(runner, "Z", SHORTCUT_KEY);
    assert_eq!(input(runner, name).text, before, "{name}");
    key(runner, "y", SHORTCUT_KEY);
    assert_eq!(input(runner, name).text, after, "{name}");
    undo(runner);
    assert_eq!(input(runner, name).text, before, "{name}");
}

// 入力欄の中では、CtrlとShiftとZも、CtrlとYも、欄の文字のやり直しである。macOSでは、ShiftとCmdとZである。Caps Lockを入れていても、CtrlとZは取り消しである。台紙は変わらない。
#[test]
fn redo_in_a_field_brings_its_characters_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    move_by(&mut runner, (30., 20.));
    let moved = frame_areas(&runner)[0];
    for name in [width_name(), "角度"] {
        check_undo_and_redo_in_the_field(&mut runner, name);
        assert_frame(&runner, moved);
    }

    let mut runner = super::format_dialog::show_with_text(&dir, &FakeDialog::default());
    super::format_dialog::press_choice(&mut runner, "影");
    for name in [
        "文字の間隔",
        "影の横のずれ",
        "影の色のコード",
        "フォントサイズ",
    ] {
        check_undo_and_redo_in_the_field(&mut runner, name);
    }
    let swatch = button_area(&runner, TEXT_COLOR).center();
    click(&mut runner, swatch);
    for name in ["HEX", "R"] {
        check_undo_and_redo_in_the_field(&mut runner, name);
    }

    let mut runner = super::drawing_options::with_drawing(&dir);
    super::drawing_options::reveal(&mut runner, "POINTS");
    check_undo_and_redo_in_the_field(&mut runner, "POINTS");
}

// 台紙の横の長さの欄でも、同じキーで、取り消しとやり直しができる。
#[test]
fn redo_in_the_field_of_the_sheet_width_brings_its_characters_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = super::sheet_settings::show_settings(&dir);
    let width = |runner: &TestingRunner| super::sheet_size_dialog::fields(runner)[0].text.clone();
    super::sheet_size_dialog::focus_width(&mut runner);
    assert_eq!(width(&runner), "600");
    runner.press_key(Key::Named(NamedKey::Backspace));
    settle(&mut runner);
    let after = width(&runner);
    assert_ne!(after, "600");

    undo(&mut runner);
    assert_eq!(width(&runner), "600");
    redo(&mut runner);
    assert_eq!(width(&runner), after);
}

// 色を選ぶパネルの欄にフォーカスがある間も、パネルが開いているだけの間も、台紙の操作は取り消されない。パネルを閉じると、取り消せる。
#[test]
fn undo_waits_while_a_color_panel_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    super::text::add_sample_text(&mut runner);
    let swatch = button_area(&runner, TEXT_COLOR).center();
    click(&mut runner, swatch);
    undo(&mut runner);
    assert_eq!(characters(&runner), "テキスト");
    type_in_panel(&mut runner, "HEX", "ff0000");
    undo(&mut runner);
    assert!(panel_area(&runner).is_some());
    assert_eq!(characters(&runner), "テキスト");

    let title = label_area(&runner, |text| text == super::format_dialog::TITLE)
        .unwrap()
        .center();
    click(&mut runner, title);
    assert!(panel_area(&runner).is_none());
    undo(&mut runner);
    undo(&mut runner);
    assert_eq!(characters(&runner), "");
}

fn check_undo_and_redo_wait(runner: &mut TestingRunner, frame: Area) {
    undo(runner);
    assert_frame(runner, frame);
    redo(runner);
    assert_frame(runner, frame);
}

fn moved_twice_and_undone(runner: &mut TestingRunner) -> [Area; 3] {
    let first = frame_areas(runner)[0];
    move_by(runner, (30., 20.));
    let second = frame_areas(runner)[0];
    move_by(runner, (30., 20.));
    let third = frame_areas(runner)[0];
    undo(runner);
    assert_frame(runner, second);
    [first, second, third]
}

// メニューが開いている間は、取り消しもやり直しもしない。メニューを閉じると、どちらもできる。
#[test]
fn undo_and_redo_wait_while_a_menu_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let [first, second, third] = moved_twice_and_undone(&mut runner);

    open_menu(&mut runner);
    check_undo_and_redo_wait(&mut runner, second);
    open_menu(&mut runner);

    redo(&mut runner);
    assert_frame(&runner, third);
    undo(&mut runner);
    undo(&mut runner);
    assert_frame(&runner, first);
}

// オブジェクトを押してから、動かす前も、動かしている途中も、離すまでは、取り消しもやり直しもしない。離すと、そのドラッグを取り消せる。
#[test]
fn undo_and_redo_wait_from_the_press_to_the_release_of_a_drag() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let [first, second, _] = moved_twice_and_undone(&mut runner);
    let from = second.center();

    runner.press_cursor(point(from));
    settle(&mut runner);
    check_undo_and_redo_wait(&mut runner, second);
    runner.move_cursor(point((from.0 + 20., from.1)));
    settle(&mut runner);
    let dragged = frame_areas(&runner)[0];
    assert_near(dragged.left, second.left + 20.);
    check_undo_and_redo_wait(&mut runner, dragged);
    runner.release_cursor(point((from.0 + 20., from.1)));
    settle(&mut runner);

    assert_frame(&runner, dragged);
    undo(&mut runner);
    assert_frame(&runner, second);
    undo(&mut runner);
    assert_frame(&runner, first);
}

// モーダルのダイアログが出ている間は、取り消しもやり直しもしない。
#[test]
fn undo_and_redo_wait_while_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    add_sample_text_without_its_dialog(&mut runner);
    let [_, second, _] = moved_twice_and_undone(&mut runner);
    press_menu(&mut runner, &menu_bar, MenuCommand::About);
    assert!(label_area(&runner, |text| text == ABOUT).is_some());

    check_undo_and_redo_wait(&mut runner, second);
}

// 日本語入力の変換中は、取り消しもやり直しもしない。変換中の文字も、台紙も、変わらない。変換をやめると、どちらもできる。
#[test]
fn undo_and_redo_wait_during_a_composition() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    let [first, second, third] = moved_twice_and_undone(&mut runner);
    compose(&mut runner, "にほ");

    check_undo_and_redo_wait(&mut runner, second);
    assert_eq!(shown_texts(&runner)[0].underlined, "にほ");

    compose(&mut runner, "");
    redo(&mut runner);
    assert_frame(&runner, third);
    undo(&mut runner);
    undo(&mut runner);
    assert_frame(&runner, first);
}

// 開いたファイルを変えてから取り消すと、保存したときと同じになるので、保存のボタンは押せなくなり、終了しても、保存を尋ねない。
#[test]
fn undo_back_to_the_saved_sheet_leaves_no_unsaved_changes() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    assert!(is_disabled(&runner, SAVE));
    move_by(&mut runner, (30., 20.));
    assert!(!is_disabled(&runner, SAVE));

    undo(&mut runner);

    assert!(is_disabled(&runner, SAVE));
    press_quit(&mut runner);
    assert!(!has_question(&runner));
}

// 保存しても、取り消しの履歴は残る。
#[test]
fn undo_goes_on_after_a_save() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("saved.zine"));
    let mut runner = image_selected(&dir, &dialog);
    let before = frame_areas(&runner)[0];
    move_by(&mut runner, (30., 20.));
    press_save(&mut runner);
    settle(&mut runner);

    undo(&mut runner);

    assert_frame(&runner, before);
    assert!(!is_disabled(&runner, SAVE));
}

// 新しい台紙を作ると、その前の操作も、台紙の作成も、背景色も、取り消せない。ファイルを開いたときも、その前の操作は取り消せない。
#[test]
fn new_and_opened_sheets_start_with_nothing_to_undo() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Image, r#""opacity": 100"#);
    let dialog = FakeDialog::opening(file);
    let mut runner = show(&dir, &dialog);
    super::text::press_add_text(&mut runner);
    press_new_sheet(&mut runner);
    press_discard(&mut runner);
    super::sheet_size_dialog::type_color_code(&mut runner, "ff0000");
    press_label(&mut runner, CREATE);
    settle(&mut runner);
    let color = sheet_corner(&mut runner);
    assert_eq!(color, [255, 0, 0]);

    undo(&mut runner);
    assert_eq!(sheet_corner(&mut runner), color);
    assert!(items(&runner).is_empty());

    super::text::press_add_text(&mut runner);
    press_open(&mut runner);
    press_discard(&mut runner);
    settle(&mut runner);
    undo(&mut runner);
    assert_eq!(items(&runner).len(), 2);
    assert!(is_disabled(&runner, SAVE));
}

fn sheet_corner(runner: &mut TestingRunner) -> [u8; 3] {
    let sheet = sheet_area(runner);
    super::sheet_view::painted_color(runner, (sheet.left + 5., sheet.top + 5.))
}

// リサイズのハンドルと回転のハンドルの、1回のドラッグが、取り消しの1回である。同じハンドルを2回引くと、2回で戻る。
#[test]
fn each_drag_of_a_handle_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let first = frame_areas(&runner)[0];
    drag_handle(&mut runner, HANDLE, (-20., -20.));
    settle(&mut runner);
    let second = frame_areas(&runner)[0];
    assert!(second.width < first.width);
    drag_handle(&mut runner, HANDLE, (-20., -20.));
    settle(&mut runner);

    undo(&mut runner);
    assert_frame(&runner, second);
    undo(&mut runner);
    assert_frame(&runner, first);

    drag_handle(&mut runner, "回転のハンドル", (40., 10.));
    settle(&mut runner);
    let turned = input(&runner, "角度").text;
    assert_ne!(turned, "0");
    drag_handle(&mut runner, "回転のハンドル", (40., 30.));
    settle(&mut runner);
    assert_ne!(input(&runner, "角度").text, turned);
    undo(&mut runner);
    assert_eq!(input(&runner, "角度").text, turned);
    undo(&mut runner);
    assert_eq!(input(&runner, "角度").text, "0");
}
