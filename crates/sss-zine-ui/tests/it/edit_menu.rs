use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::AppExit;
use tempfile::TempDir;

use super::angle_field::OPACITY;
use super::file_menu::{
    accessible_name_of, is_disabled_at, menu_item, row_of, texts_in_the_row_of,
};
use super::format_spacing::{input, replace};
use super::keyboard::{focused_area, press, shift_tab};
use super::language::{in_each_language, tr};
use super::leaving::{has_label, has_question, launch};
use super::saving::{FakeDialog, show};
use super::selection::frame_areas;
use super::sheet_view::{Area, cancelled_dialogs, label_area, sheet_area, start_empty};
use super::size_fields::width_name;
use super::text::{add_sample_text, click, items};
use super::typing::{shown_texts, type_characters};
use super::undo_keys::{
    assert_frame, characters, image_selected, move_by, moved_twice_and_undone, type_apart, undo,
    with_text,
};
use super::waiting::{focused_role, settle};

const FILE: &str = "ファイル";
pub(super) const EDIT: &str = "編集";
pub(super) const UNDO: &str = "取り消し";
pub(super) const REDO: &str = "やり直し";
const SAVE_AS: &str = "別名で保存...";

fn title(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |label| label == text).unwrap_or_else(|| panic!("missing the menu: {text}"))
}

pub(super) fn open(runner: &mut TestingRunner, text: &str) {
    let at = title(runner, text).center();
    click(runner, at);
    settle(runner);
}

pub(super) fn choose(runner: &mut TestingRunner, item: &str) {
    open(runner, EDIT);
    let at = menu_item(runner, item).center();
    assert!(!is_disabled_at(runner, at), "{item}");
    click(runner, at);
    settle(runner);
    assert!(!has_label(runner, item));
}

pub(super) fn can_choose(runner: &TestingRunner) -> [bool; 2] {
    [UNDO, REDO].map(|item| !is_disabled_at(runner, menu_item(runner, item).center()))
}

// 「編集」は「ファイル」の右にあり、押すと「取り消し」と「やり直し」が上から並ぶ。それぞれの右に、ショートカットのCtrl+ZとCtrl+Yが出る。
#[test]
fn edit_menu_right_of_the_file_menu_shows_its_items_with_their_shortcuts() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let (file, edit) = (title(&runner, FILE), title(&runner, EDIT));
    assert!(file.right() < edit.left);
    assert!((file.top - edit.top).abs() < 1.);

    open(&mut runner, EDIT);

    assert!(menu_item(&runner, UNDO).top < menu_item(&runner, REDO).top);
    assert!((menu_item(&runner, UNDO).left - edit.left).abs() < 20.);
    assert_eq!(texts_in_the_row_of(&runner, UNDO), [UNDO, "Ctrl+Z"]);
    assert_eq!(texts_in_the_row_of(&runner, REDO), [REDO, "Ctrl+Y"]);
}

// 「取り消し」と「やり直し」は、画像の移動を戻し、また進める。戻すものも、進めるものもない間は、その項目は押せない。
#[test]
fn edit_items_undo_and_redo_and_are_disabled_with_nothing_to_do() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let before = frame_areas(&runner)[0];
    open(&mut runner, EDIT);
    assert_eq!(can_choose(&runner), [false, false]);
    open(&mut runner, EDIT);
    move_by(&mut runner, (30., 20.));
    let after = frame_areas(&runner)[0];
    open(&mut runner, EDIT);
    assert_eq!(can_choose(&runner), [true, false]);
    open(&mut runner, EDIT);

    choose(&mut runner, UNDO);
    assert_frame(&runner, before);
    assert!(items(&runner)[0].is_selected);
    open(&mut runner, EDIT);
    assert_eq!(can_choose(&runner), [false, true]);
    open(&mut runner, EDIT);

    choose(&mut runner, REDO);
    assert_frame(&runner, after);
}

// 押せない項目を押しても、何も起きず、メニューは開いたままである。
#[test]
fn pressing_a_disabled_edit_item_does_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    move_by(&mut runner, (30., 20.));
    let after = frame_areas(&runner)[0];
    open(&mut runner, EDIT);

    let redo = menu_item(&runner, REDO).center();
    click(&mut runner, redo);
    settle(&mut runner);

    assert_frame(&runner, after);
    assert!(has_label(&runner, REDO));
}

// カーソルが出ているテキストでは、項目は、キーと同じく、打った文字をまとまりで戻す。カーソルは出たままで、続けて文字を打てる。
#[test]
fn edit_items_undo_typing_and_the_text_stays_editable() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    move_by(&mut runner, (20., 30.));
    type_apart(&mut runner, "bc");
    assert_eq!(characters(&runner), "テキストbc");

    choose(&mut runner, UNDO);
    assert_eq!(characters(&runner), "テキスト");
    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));
    choose(&mut runner, REDO);
    assert_eq!(characters(&runner), "テキストbc");
    choose(&mut runner, UNDO);
    type_apart(&mut runner, "d");

    assert_eq!(characters(&runner), "テキストd");
}

// 入力欄に打ったままメニューを開くと、欄はフォーカスを失い、打った値が確定する。「取り消し」は、その値の全体を1回で戻し、「やり直し」は、打ち終えた値に進める。打ちながら効く欄でも、離れたときに効く欄でも、同じである。
#[test]
fn undo_item_takes_back_the_whole_value_typed_in_a_field() {
    for (name, text) in [(OPACITY, "42"), (width_name(), "57")] {
        let dir = TempDir::new().unwrap();
        let mut runner = image_selected(&dir, &FakeDialog::default());
        move_by(&mut runner, (30., 20.));
        let left = frame_areas(&runner)[0].left;
        let before = input(&runner, name).text;
        replace(&mut runner, name, text);
        settle(&mut runner);
        assert_eq!(input(&runner, name).text, text, "{name}");

        choose(&mut runner, UNDO);
        assert_eq!(input(&runner, name).text, before, "{name}");
        assert!((frame_areas(&runner)[0].left - left).abs() < 0.5, "{name}");

        choose(&mut runner, REDO);
        assert_eq!(input(&runner, name).text, text, "{name}");
        open(&mut runner, EDIT);
        assert_eq!(can_choose(&runner), [true, false], "{name}");
    }
}

pub(super) fn go_back_to_a_field(runner: &mut TestingRunner) {
    for _ in 0..40 {
        if focused_role(runner) == Some(AccessibilityRole::TextInput) {
            return;
        }
        shift_tab(runner);
    }
    panic!("no field took the focus");
}

// メニューを開いたまま、Shift+Tabで入力欄にフォーカスを移しても、項目は押せる。「取り消し」は、欄からフォーカスを外し、台紙の操作を1つだけ戻す。
#[test]
fn edit_items_stay_enabled_after_shift_tab_moves_the_focus_to_a_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let [first, _, _] = moved_twice_and_undone(&mut runner);
    open(&mut runner, EDIT);

    go_back_to_a_field(&mut runner);

    assert_eq!(can_choose(&runner), [true, true]);
    let undo_item = menu_item(&runner, UNDO).center();
    click(&mut runner, undo_item);
    settle(&mut runner);

    assert_ne!(
        focused_role(&mut runner),
        Some(AccessibilityRole::TextInput)
    );
    assert_frame(&runner, first);
}

// 「ファイル」のメニューが開いているときに「編集」を押すと、「編集」のメニューに替わる。もう一度押すと、閉じる。
#[test]
fn pressing_the_edit_menu_takes_the_place_of_the_open_file_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    open(&mut runner, FILE);
    assert!(has_label(&runner, SAVE_AS));

    open(&mut runner, EDIT);
    assert!(!has_label(&runner, SAVE_AS));
    assert!(has_label(&runner, UNDO));

    open(&mut runner, FILE);
    assert!(has_label(&runner, SAVE_AS));
    assert!(!has_label(&runner, UNDO));

    open(&mut runner, EDIT);
    open(&mut runner, EDIT);
    assert!(!has_label(&runner, UNDO));
}

// Escキーを押すか、メニューの外を押すと、「編集」のメニューは閉じる。
#[test]
fn escape_and_a_press_outside_close_the_edit_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    open(&mut runner, EDIT);
    press(&mut runner, Key::Named(NamedKey::Escape));
    assert!(!has_label(&runner, UNDO));

    let edit = title(&runner, EDIT);
    for at in [
        sheet_area(&runner).center(),
        (edit.right() + 300., edit.center().1),
    ] {
        open(&mut runner, EDIT);
        assert!(has_label(&runner, UNDO));
        click(&mut runner, at);
        assert!(!has_label(&runner, UNDO), "{at:?}");
    }
}

// キーボードだけで、「編集」を開き、「取り消し」を選べる。Tabは、「ファイル」の次に「編集」、開いたメニューの順に進む。メニューの中では、下の矢印のキーで項目に移る。
#[test]
fn undo_item_is_chosen_with_the_keyboard() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let before = frame_areas(&runner)[0];
    move_by(&mut runner, (30., 20.));
    let is_at = |runner: &mut TestingRunner, area: Area| {
        focused_area(runner).is_some_and(|focused| focused.contains(area.center()))
    };
    let (file, edit) = (title(&runner, FILE), title(&runner, EDIT));
    for _ in 0..60 {
        if is_at(&mut runner, file) {
            break;
        }
        press(&mut runner, Key::Named(NamedKey::Tab));
    }
    assert!(is_at(&mut runner, file));

    press(&mut runner, Key::Named(NamedKey::Tab));
    assert!(is_at(&mut runner, edit));
    press(&mut runner, Key::Named(NamedKey::Enter));
    let undo_item = menu_item(&runner, UNDO);
    press(&mut runner, Key::Named(NamedKey::Tab));
    assert_eq!(focused_role(&mut runner), Some(AccessibilityRole::Menu));
    press(&mut runner, Key::Named(NamedKey::ArrowDown));
    assert!(is_at(&mut runner, undo_item));
    press(&mut runner, Key::Named(NamedKey::Enter));

    assert_frame(&runner, before);
    assert!(!has_label(&runner, UNDO));
}

// 「編集」のメニューが開いている間は、取り消しのキーは効かず、打った文字は、選んでいるテキストに入らない。
#[test]
fn keys_do_not_reach_the_sheet_while_the_edit_menu_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_text(&dir);
    open(&mut runner, EDIT);

    undo(&mut runner);
    type_characters(&mut runner, "x");
    settle(&mut runner);

    assert_eq!(characters(&runner), "テキスト");
}

// 台紙のない画面にも「編集」があり、項目は、どちらも押せない。
#[test]
fn edit_items_are_disabled_without_a_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_empty(dir.path(), cancelled_dialogs(), AppExit::new(|| ()), None);

    open(&mut runner, EDIT);

    assert_eq!(can_choose(&runner), [false, false]);
}

// 項目は、支援技術に、メニューの項目として、名前だけで伝わる。押せない項目も、同じである。
#[test]
fn edit_items_are_menu_items_named_by_their_text_alone() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    move_by(&mut runner, (30., 20.));

    open(&mut runner, EDIT);

    assert_eq!(can_choose(&runner), [true, false]);
    for item in [UNDO, REDO] {
        let role = row_of(&runner, item)
            .element()
            .accessibility()
            .builder
            .role();
        assert_eq!(role, AccessibilityRole::MenuItem);
        assert_eq!(accessible_name_of(&runner, item).as_deref(), Some(item));
    }
}

// メニューの名前と項目は、英語の画面では英語で出る。どちらの言語でも、項目は1行に収まる。
#[test]
fn edit_menu_follows_the_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = show(&dir, &FakeDialog::default());

        open(&mut runner, tr(EDIT, "Edit"));

        let heights =
            [tr(UNDO, "Undo"), tr(REDO, "Redo")].map(|item| menu_item(&runner, item).height);
        assert!((heights[0] - heights[1]).abs() < heights[0] / 2.);
        assert!(heights[0] < title(&runner, tr(EDIT, "Edit")).height * 1.5);
    });
}

// 「編集」のメニューを開いたまま、×ボタンで保存するかを尋ねるダイアログが出ると、メニューは閉じる。
#[test]
fn question_from_the_close_button_closes_the_edit_menu() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    add_sample_text(&mut launched.runner);
    open(&mut launched.runner, EDIT);
    assert!(has_label(&launched.runner, UNDO));

    launched.exit.on_close();
    settle(&mut launched.runner);

    assert!(has_question(&launched.runner));
    assert!(!has_label(&launched.runner, UNDO));
}
