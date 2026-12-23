use std::sync::{Arc, Mutex};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::Language;
use sss_zine_ui::{AppExit, EditCommand, EnabledEditItems, MenuBar, MenuCommand, menu_texts};
use tempfile::TempDir;

use super::angle_field::OPACITY;
use super::color_panel::{TEXT_COLOR, button_area, panel_area};
use super::delete_key::send_key;
use super::dragging::point;
use super::drawing_menu::open_menu;
use super::format_spacing::{focus, input, replace};
use super::leaving::press_discard;
use super::modal_input::{press_menu, with_menu_bar};
use super::number_sliders::{open_slider, slider_values};
use super::saving::FakeDialog;
use super::sheet_size_dialog::focus_width;
use super::sheet_view::{cancelled_dialogs, press_label, start_with_menu_bar};
use super::size_fields::{height_name, width_name};
use super::text::{add_sample_text_without_its_dialog, click, items};
use super::typing::{compose, shown_texts};
use super::undo_keys::{
    assert_frame, characters, move_by, moved_twice_and_undone, redo, type_apart, undo,
};
use super::waiting::{focused_role, settle};

const NEITHER: EnabledEditItems = EnabledEditItems {
    undo: false,
    redo: false,
};
const BOTH: EnabledEditItems = EnabledEditItems {
    undo: true,
    redo: true,
};

const ONLY_UNDO: EnabledEditItems = EnabledEditItems {
    undo: true,
    redo: false,
};
const LETTER_SPACING: &str = "文字の間隔";

type Told = Arc<Mutex<EnabledEditItems>>;

fn listening() -> (MenuBar, Told) {
    let menu_bar = MenuBar::new();
    let told = Told::default();
    menu_bar.on_edit_items({
        let told = told.clone();
        move |items| *told.lock().unwrap() = items
    });
    (menu_bar, told)
}

fn with_text(dir: &TempDir) -> (TestingRunner, MenuBar, Told) {
    let (menu_bar, told) = listening();
    let mut runner = with_menu_bar(dir, &FakeDialog::default(), &menu_bar);
    add_sample_text_without_its_dialog(&mut runner);
    settle(&mut runner);
    (runner, menu_bar, told)
}

fn assert_told(told: &Told, expected: EnabledEditItems) {
    assert_eq!(*told.lock().unwrap(), expected);
}

fn choose(runner: &mut TestingRunner, menu_bar: &MenuBar, command: EditCommand) {
    menu_bar.press_edit(command);
    settle(runner);
}

fn is_in_a_field(runner: &mut TestingRunner) -> bool {
    focused_role(runner) == Some(AccessibilityRole::TextInput)
}

// 台紙に戻すものと進めるものがあるかどうかが、変わるたびに、メニューバーに知らされる。新しい台紙を作ると、どちらもなくなる。
#[test]
fn menu_bar_is_told_whether_there_is_something_to_undo_and_redo() {
    let dir = TempDir::new().unwrap();
    let (menu_bar, told) = listening();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    settle(&mut runner);
    assert_told(&told, NEITHER);

    add_sample_text_without_its_dialog(&mut runner);
    settle(&mut runner);
    assert_told(&told, ONLY_UNDO);
    undo(&mut runner);
    assert_told(&told, BOTH);
    undo(&mut runner);
    assert_told(
        &told,
        EnabledEditItems {
            undo: false,
            redo: true,
        },
    );

    press_menu(&mut runner, &menu_bar, MenuCommand::New);
    press_discard(&mut runner);
    press_label(&mut runner, "作成");
    settle(&mut runner);
    assert_told(&told, NEITHER);
}

// ドラッグの間は、どちらの項目も選べないと知らされる。離すと、また選べる。
#[test]
fn menu_bar_is_told_that_neither_item_works_during_a_drag() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, told) = with_text(&dir);
    super::selection::click_item(&mut runner, 0);
    let [_, second, _] = moved_twice_and_undone(&mut runner);
    assert_told(&told, BOTH);
    let from = (second.left + second.width / 4., second.top - 4.);

    runner.press_cursor(point(from));
    settle(&mut runner);
    assert_told(&told, NEITHER);
    runner.release_cursor(point(from));
    settle(&mut runner);

    assert_told(&told, BOTH);
}

// メニュー、スライダー、色を選ぶパネルが開いている間は、どちらの項目も選べないと知らされる。閉じると、また選べる。
#[test]
fn menu_bar_is_told_that_neither_item_works_while_a_list_or_a_panel_is_open() {
    let dir = TempDir::new().unwrap();
    let (menu_bar, told) = listening();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    super::text::add_sample_text(&mut runner);
    settle(&mut runner);
    type_apart(&mut runner, " b");
    undo(&mut runner);
    assert_told(&told, BOTH);

    open_menu(&mut runner);
    settle(&mut runner);
    assert_told(&told, NEITHER);
    open_menu(&mut runner);
    settle(&mut runner);
    assert_told(&told, BOTH);

    open_slider(&mut runner, LETTER_SPACING);
    settle(&mut runner);
    assert_told(&told, NEITHER);
    open_slider(&mut runner, LETTER_SPACING);
    settle(&mut runner);
    assert_told(&told, BOTH);

    let swatch = button_area(&runner, TEXT_COLOR).center();
    click(&mut runner, swatch);
    settle(&mut runner);
    assert!(panel_area(&runner).is_some());
    assert_told(&told, NEITHER);
    click(&mut runner, swatch);
    settle(&mut runner);
    assert!(panel_area(&runner).is_none());
    assert_told(&told, BOTH);
}

// モーダルのダイアログが出ている間と、テキストオブジェクトでの日本語入力の変換中は、どちらの項目も選べないと知らされる。
#[test]
fn menu_bar_is_told_that_neither_item_works_under_a_dialog_and_during_a_composition_in_a_text() {
    let dir = TempDir::new().unwrap();
    let (mut runner, menu_bar, told) = with_text(&dir);
    moved_twice_and_undone(&mut runner);
    assert_told(&told, BOTH);

    compose(&mut runner, "にほ");
    settle(&mut runner);
    assert_told(&told, NEITHER);
    compose(&mut runner, "");
    settle(&mut runner);
    assert_told(&told, BOTH);

    press_menu(&mut runner, &menu_bar, MenuCommand::About);
    assert_told(&told, NEITHER);
}

// 台紙の画面の入力欄にフォーカスがある間は、進めるものがなくても、どちらの項目も選べると知らされる。欄を離れると、台紙の決まりに戻る。
#[test]
fn menu_bar_is_told_that_both_items_work_in_a_field() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, told) = with_text(&dir);

    focus(&mut runner, width_name());
    assert_told(&told, BOTH);
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);

    assert_told(&told, ONLY_UNDO);
}

// モーダルのダイアログの入力欄にフォーカスがある間は、どちらの項目も選べないと知らされる。
#[test]
fn menu_bar_is_told_that_neither_item_works_in_a_field_of_a_dialog() {
    let dir = TempDir::new().unwrap();
    let (menu_bar, told) = listening();
    let mut runner = start_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    press_menu(&mut runner, &menu_bar, MenuCommand::New);

    focus_width(&mut runner);
    settle(&mut runner);

    assert!(is_in_a_field(&mut runner));
    assert_told(&told, NEITHER);
}

fn with_an_open_letter_spacing_slider(dir: &TempDir) -> (TestingRunner, MenuBar, Told) {
    let (menu_bar, told) = listening();
    let mut runner = with_menu_bar(dir, &FakeDialog::default(), &menu_bar);
    super::text::add_sample_text(&mut runner);
    focus(&mut runner, LETTER_SPACING);
    assert_told(&told, BOTH);
    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::ALT);
    settle(&mut runner);
    assert!(slider_values(&runner, LETTER_SPACING).is_some());
    (runner, menu_bar, told)
}

// 入力欄でAlt+↓を押してスライダーを開くと、どちらの項目も選べないと知らされる。Enterで閉じると、フォーカスは欄に戻り、また選べる。
#[test]
fn menu_bar_is_told_that_neither_item_works_while_a_slider_opened_by_the_keyboard_is_open() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, told) = with_an_open_letter_spacing_slider(&dir);
    assert_told(&told, NEITHER);

    runner.press_key(Key::Named(NamedKey::Enter));
    settle(&mut runner);

    assert!(slider_values(&runner, LETTER_SPACING).is_none());
    assert!(is_in_a_field(&mut runner));
    assert_told(&told, BOTH);
}

// 入力欄でAlt+↓を押した直後、スライダーが開いていて、フォーカスがまだ欄にあるときに「取り消し」を選んでも、何も起きない。スライダーは開いたままで、文字は戻らない。
#[test]
fn undo_item_of_the_menu_bar_waits_while_an_opening_slider_has_no_focus_yet() {
    let dir = TempDir::new().unwrap();
    let (menu_bar, _told) = listening();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    super::text::add_sample_text(&mut runner);
    focus(&mut runner, LETTER_SPACING);
    let field = runner.sync_and_update().focus;

    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowDown),
        code: Code::ArrowDown,
        modifiers: Modifiers::ALT,
    });
    assert_eq!(runner.sync_and_update().focus, field);
    assert!(slider_values(&runner, LETTER_SPACING).is_some());
    choose(&mut runner, &menu_bar, EditCommand::Undo);

    assert!(slider_values(&runner, LETTER_SPACING).is_some());
    assert_eq!(characters(&runner), "テキスト");
}

// 入力欄での日本語入力の変換中は、どちらの項目も選べないと知らされる。変換が終わるか、別の欄に移ると、また選べる。
#[test]
fn menu_bar_is_told_that_neither_item_works_during_a_composition_in_a_field() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, told) = with_text(&dir);
    focus(&mut runner, width_name());
    assert_told(&told, BOTH);

    compose(&mut runner, "に");
    settle(&mut runner);
    assert_told(&told, NEITHER);
    compose(&mut runner, "");
    settle(&mut runner);
    assert_told(&told, BOTH);

    compose(&mut runner, "に");
    settle(&mut runner);
    focus(&mut runner, height_name());
    assert_told(&told, BOTH);
}

// メニューバーの項目は、選ばれるたびに、台紙の操作を1回だけ戻し、1回だけ進める。
#[test]
fn menu_bar_items_undo_and_redo_one_step() {
    let dir = TempDir::new().unwrap();
    let (mut runner, menu_bar, _told) = with_text(&dir);
    let [first, second, third] = moved_twice_and_undone(&mut runner);
    redo(&mut runner);
    assert_frame(&runner, third);

    choose(&mut runner, &menu_bar, EditCommand::Undo);
    assert_frame(&runner, second);
    choose(&mut runner, &menu_bar, EditCommand::Undo);
    assert_frame(&runner, first);
    choose(&mut runner, &menu_bar, EditCommand::Redo);
    assert_frame(&runner, second);
}

// 入力欄に値を打った直後に「取り消し」を選ぶと、欄はフォーカスを失い、打った値の全体が1回で戻る。その前の移動は戻らない。「やり直し」は、打ち終えた値に進める。打ちながら効く欄でも、離れたときに効く欄でも、同じである。
#[test]
fn undo_item_of_the_menu_bar_leaves_the_field_and_takes_back_the_whole_typed_value() {
    for (name, text) in [
        (OPACITY, "42"),
        ("角度", "15"),
        (width_name(), "57"),
        ("フォントサイズ", "31"),
        (LETTER_SPACING, "12"),
        ("影のぼかし", "23"),
        ("影の色のコード", "#123456"),
    ] {
        let dir = TempDir::new().unwrap();
        let (menu_bar, _told) = listening();
        let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
        super::text::add_sample_text(&mut runner);
        super::format_dialog::press_choice(&mut runner, "影");
        settle(&mut runner);
        move_by(&mut runner, (20., 30.));
        let moved = super::selection::frame_areas(&runner)[0];
        let before = input(&runner, name).text;
        replace(&mut runner, name, text);
        assert_eq!(input(&runner, name).text, text, "{name}");

        choose(&mut runner, &menu_bar, EditCommand::Undo);
        assert!(!is_in_a_field(&mut runner), "{name}");
        assert_eq!(input(&runner, name).text, before, "{name}");
        assert_frame(&runner, moved);

        choose(&mut runner, &menu_bar, EditCommand::Redo);
        assert_eq!(input(&runner, name).text, text, "{name}");
    }
}

// 入力欄に値を打ってから、「取り消し」を続けて2回選ぶと、1回目が打った値を戻し、2回目がその前の移動を戻す。
#[test]
fn two_undo_items_in_a_row_take_back_the_typed_value_and_then_the_step_before() {
    let dir = TempDir::new().unwrap();
    let (mut runner, menu_bar, _told) = with_text(&dir);
    let first = super::selection::frame_areas(&runner)[0];
    let before = input(&runner, OPACITY).text;
    move_by(&mut runner, (20., 30.));
    replace(&mut runner, OPACITY, "42");

    menu_bar.press_edit(EditCommand::Undo);
    menu_bar.press_edit(EditCommand::Undo);
    settle(&mut runner);

    assert_eq!(input(&runner, OPACITY).text, before);
    assert_frame(&runner, first);
    assert_eq!(items(&runner).len(), 1);
}

// 入力欄に何も打たずに「取り消し」を選ぶと、欄はフォーカスを失い、台紙の前の操作が戻る。
#[test]
fn undo_item_of_the_menu_bar_in_an_untouched_field_takes_back_the_step_before() {
    let dir = TempDir::new().unwrap();
    let (mut runner, menu_bar, _told) = with_text(&dir);
    let first = super::selection::frame_areas(&runner)[0];
    move_by(&mut runner, (20., 30.));
    focus(&mut runner, width_name());

    choose(&mut runner, &menu_bar, EditCommand::Undo);

    assert!(!is_in_a_field(&mut runner));
    assert_frame(&runner, first);
}

// カーソルが出ているテキストでは、「取り消し」は、打った文字を1つのまとまりだけ戻す。カーソルは出たままで、続けて文字を打てる。
#[test]
fn undo_item_of_the_menu_bar_undoes_one_run_of_typing() {
    let dir = TempDir::new().unwrap();
    let (mut runner, menu_bar, _told) = with_text(&dir);
    type_apart(&mut runner, " b");
    assert_eq!(characters(&runner), "テキスト b");

    choose(&mut runner, &menu_bar, EditCommand::Undo);
    assert_eq!(characters(&runner), "テキスト ");
    assert_eq!(shown_texts(&runner)[0].cursor, Some(5));
    type_apart(&mut runner, "c");

    assert_eq!(characters(&runner), "テキスト c");
}

// 欄での日本語入力の変換中に項目が選ばれても、何も起きず、欄はフォーカスを失わない。
#[test]
fn menu_bar_items_do_nothing_during_a_composition_in_a_field() {
    let dir = TempDir::new().unwrap();
    let (mut runner, menu_bar, _told) = with_text(&dir);
    let [_, second, _] = moved_twice_and_undone(&mut runner);
    focus(&mut runner, width_name());
    compose(&mut runner, "に");
    settle(&mut runner);

    for command in [EditCommand::Undo, EditCommand::Redo] {
        choose(&mut runner, &menu_bar, command);
        assert!(is_in_a_field(&mut runner));
        assert_frame(&runner, second);
    }
}

// スライダーが開いている間と、モーダルのダイアログが出ている間に項目が選ばれても、台紙は変わらない。
#[test]
fn menu_bar_items_do_nothing_under_an_open_slider_and_a_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, menu_bar, _told) = with_an_open_letter_spacing_slider(&dir);
    choose(&mut runner, &menu_bar, EditCommand::Undo);
    assert!(slider_values(&runner, LETTER_SPACING).is_some());
    assert_eq!(characters(&runner), "テキスト");

    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);
    press_menu(&mut runner, &menu_bar, MenuCommand::About);
    choose(&mut runner, &menu_bar, EditCommand::Undo);

    assert_eq!(characters(&runner), "テキスト");
}

// メニューバーの「編集」のメニューの文字は、言語ごとに、同じ訳のファイルから作られる。
#[test]
fn edit_menu_texts_follow_the_language() {
    let texts = [Language::English, Language::Japanese].map(menu_texts);

    assert_eq!(
        texts.map(|texts| [texts.edit, texts.undo, texts.redo]),
        [["Edit", "Undo", "Redo"], ["編集", "取り消し", "やり直し"]]
    );
}
