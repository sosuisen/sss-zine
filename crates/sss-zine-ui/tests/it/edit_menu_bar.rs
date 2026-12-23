use std::sync::{Arc, Mutex};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::Language;
use sss_zine_ui::{AppExit, EditCommand, EnabledEditItems, MenuBar, MenuCommand, menu_texts};
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::color_panel::{TEXT_COLOR, button_area, panel_area};
use super::dragging::point;
use super::drawing_menu::open_menu;
use super::format_spacing::{focus, input, replace};
use super::leaving::press_discard;
use super::modal_input::{press_menu, with_menu_bar};
use super::number_sliders::open_slider;
use super::saving::FakeDialog;
use super::sheet_size_dialog::focus_width;
use super::sheet_view::{
    cancelled_dialogs, press_label, scale_label, sheet_area, start_with_menu_bar,
};
use super::size_fields::{height_name, width_name};
use super::text::{add_sample_text_without_its_dialog, click, items};
use super::typing::{compose, shown_texts};
use super::undo_keys::{
    assert_frame, characters, move_by, moved_twice_and_undone, redo, type_apart, undo,
};
use super::waiting::settle;
use super::zooming::turn_wheel;

const NEITHER: EnabledEditItems = EnabledEditItems {
    undo: false,
    redo: false,
};
const BOTH: EnabledEditItems = EnabledEditItems {
    undo: true,
    redo: true,
};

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

fn choose_holding(runner: &mut TestingRunner, command: EditCommand, held: Modifiers) {
    for event in command.key_events(held) {
        runner.send_event(event);
        runner.sync_and_update();
    }
    settle(runner);
}

fn choose(runner: &mut TestingRunner, command: EditCommand) {
    choose_holding(runner, command, Modifiers::empty());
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
    assert_told(
        &told,
        EnabledEditItems {
            undo: true,
            redo: false,
        },
    );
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

    open_slider(&mut runner, "文字の間隔");
    settle(&mut runner);
    assert_told(&told, NEITHER);
    open_slider(&mut runner, "文字の間隔");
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

// 入力欄にフォーカスがある間は、台紙を作る前のダイアログの欄でも、どちらの項目も選べると知らされる。欄を離れると、台紙の決まりに戻る。
#[test]
fn menu_bar_is_told_that_both_items_work_in_a_field() {
    let dir = TempDir::new().unwrap();
    let (menu_bar, told) = listening();
    let mut runner = start_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    press_menu(&mut runner, &menu_bar, MenuCommand::New);
    assert_told(&told, NEITHER);
    focus_width(&mut runner);
    settle(&mut runner);
    assert_told(&told, BOTH);
    press_label(&mut runner, "作成");
    settle(&mut runner);
    assert_told(&told, NEITHER);

    add_sample_text_without_its_dialog(&mut runner);
    focus(&mut runner, width_name());
    assert_told(&told, BOTH);
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);
    assert_told(
        &told,
        EnabledEditItems {
            undo: true,
            redo: false,
        },
    );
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

// メニューバーの項目がウィンドウに送るキーは、台紙の操作を1回だけ戻し、1回だけ進める。
#[test]
fn keys_of_the_menu_bar_items_undo_and_redo_one_step() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, _told) = with_text(&dir);
    let [first, second, third] = moved_twice_and_undone(&mut runner);
    redo(&mut runner);
    assert_frame(&runner, third);

    choose(&mut runner, EditCommand::Undo);
    assert_frame(&runner, second);
    choose(&mut runner, EditCommand::Undo);
    assert_frame(&runner, first);
    choose(&mut runner, EditCommand::Redo);
    assert_frame(&runner, second);
}

// 幅の欄にフォーカスがあるとき、そのキーは、欄の文字だけを戻し、また進める。欄はフォーカスを失わず、台紙は変わらない。
#[test]
fn keys_of_the_menu_bar_items_work_on_the_characters_of_the_focused_width_field() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, told) = with_text(&dir);
    move_by(&mut runner, (20., 30.));
    let moved = super::selection::frame_areas(&runner)[0];
    let before = input(&runner, width_name()).text;
    replace(&mut runner, width_name(), "7");
    settle(&mut runner);

    choose(&mut runner, EditCommand::Undo);
    assert_eq!(input(&runner, width_name()).text, before);
    choose(&mut runner, EditCommand::Redo);
    assert_eq!(input(&runner, width_name()).text, "7");
    choose(&mut runner, EditCommand::Undo);

    assert_told(&told, BOTH);
    assert_frame(&runner, moved);
    assert_eq!(items(&runner).len(), 1);
}

// カーソルが出ているテキストでは、そのキーは、打った文字を1つのまとまりだけ戻す。カーソルは出たままである。
#[test]
fn keys_of_the_menu_bar_items_undo_one_run_of_typing() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, _told) = with_text(&dir);
    type_apart(&mut runner, " b");
    assert_eq!(characters(&runner), "テキスト b");

    choose(&mut runner, EditCommand::Undo);

    assert_eq!(characters(&runner), "テキスト ");
    assert_eq!(shown_texts(&runner)[0].cursor, Some(5));
}

// 項目をクリックした後にホイールを回しても、台紙の大きさは変わらない。ショートカットのキーを押したまま選んだときは、続けてホイールを回すと、拡大する。
#[test]
fn wheel_after_a_menu_bar_item_zooms_only_while_the_shortcut_key_is_held() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _menu_bar, _told) = with_text(&dir);
    let at = sheet_area(&runner).center();
    let scale = scale_label(&runner).1;

    choose(&mut runner, EditCommand::Undo);
    turn_wheel(&mut runner, at, 50.);
    assert_eq!(scale_label(&runner).1, scale);

    choose_holding(&mut runner, EditCommand::Redo, SHORTCUT_KEY);
    turn_wheel(&mut runner, at, 50.);
    assert!(scale_label(&runner).1 > scale);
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
