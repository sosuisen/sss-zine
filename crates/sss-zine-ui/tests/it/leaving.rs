use std::{cell::Cell, rc::Rc};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::{MAX_SAVE_FILE_SIZE, read_zine};
use sss_zine_ui::AppExit;
use tempfile::TempDir;

use super::font_size::{field_text, focus_field};
use super::saving::{FakeDialog, file_names, press_save, says_that_the_save_failed};
use super::sheet_size_dialog::send_in_one_batch;
use super::sheet_view::{Area, area_of, label_area, show_sheet_with_exit};
use super::text::{add_sample_text, click, press_add_text};
use super::typing::shown_texts;

const QUESTION: &str = "保存していない変更があります。保存しますか。";
const SAVE: &str = "保存";
const DISCARD: &str = "保存しない";
const CANCEL: &str = "キャンセル";
const FILE: &str = "ファイル";
const NEW_SHEET: &str = "新規作成";
const OPEN: &str = "開く";
const SHEET_SIZE: &str = "台紙サイズ";

pub(super) struct Launched {
    pub(super) runner: TestingRunner,
    pub(super) dialog: FakeDialog,
    pub(super) exits: Rc<Cell<usize>>,
    pub(super) exit: AppExit,
}

pub(super) fn launch(dir: &TempDir, dialog: &FakeDialog) -> Launched {
    let exits = Rc::new(Cell::new(0));
    let exit = AppExit::new({
        let exits = exits.clone();
        move || exits.set(exits.get() + 1)
    });
    let runner = show_sheet_with_exit(dir.path(), dialog.dialogs(), exit.clone());
    Launched {
        runner,
        dialog: dialog.clone(),
        exits,
        exit,
    }
}

pub(super) fn label_areas(runner: &TestingRunner, text: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|label| label.text == text)
            .map(|_| area_of(&node))
    })
}

pub(super) fn has_label(runner: &TestingRunner, text: &str) -> bool {
    !label_areas(runner, text).is_empty()
}

pub(super) fn has_question(runner: &TestingRunner) -> bool {
    has_label(runner, QUESTION)
}

fn lowest_label(runner: &TestingRunner, text: &str) -> Area {
    label_areas(runner, text)
        .into_iter()
        .max_by(|first, second| first.top.total_cmp(&second.top))
        .unwrap_or_else(|| panic!("missing label: {text}"))
}

pub(super) fn press_discard(runner: &mut TestingRunner) {
    assert!(has_question(runner), "missing the question");
    press_answer(runner, DISCARD);
}

pub(super) fn press_answer(runner: &mut TestingRunner, text: &str) {
    let button = lowest_label(runner, text);
    click(runner, button.center());
}

fn press_toolbar(runner: &mut TestingRunner, text: &str) {
    let button = label_area(runner, |label| label == text).expect("missing the button");
    click(runner, button.center());
}

fn press_menu_item(runner: &mut TestingRunner, text: &str) {
    let file = label_area(runner, |label| label == FILE).expect("missing the file menu");
    click(runner, file.center());
    let item = lowest_label(runner, text);
    click(runner, item.center());
}

pub(super) fn press_new_sheet(runner: &mut TestingRunner) {
    press_toolbar(runner, NEW_SHEET);
}

pub(super) fn press_open(runner: &mut TestingRunner) {
    press_toolbar(runner, OPEN);
}

pub(super) fn press_quit(runner: &mut TestingRunner) {
    press_menu_item(runner, "終了");
}

type Request = fn(&mut TestingRunner);

fn requests() -> [(&'static str, Request); 5] {
    [
        ("new sheet button", press_new_sheet),
        ("open button", press_open),
        ("new item", |runner| press_menu_item(runner, "新規...")),
        ("open item", |runner| press_menu_item(runner, "開く...")),
        ("quit item", press_quit),
    ]
}

fn did_something(launched: &Launched) -> bool {
    launched.dialog.open_asked() > 0
        || launched.exits.get() > 0
        || has_label(&launched.runner, SHEET_SIZE)
}

// 保存していない変更があるときに、「新規作成」「開く」「新規...」「開く...」「終了」を押すと、保存するかを尋ねるダイアログが出る。元の操作は、まだ動かない。
#[test]
fn leaving_with_unsaved_changes_shows_the_question_first() {
    for (name, request) in requests() {
        let dir = TempDir::new().unwrap();
        let mut launched = launch(&dir, &FakeDialog::default());
        assert!(!has_question(&launched.runner));

        request(&mut launched.runner);

        assert!(has_question(&launched.runner), "{name}");
        assert!(!did_something(&launched), "{name}");
    }
}

// ダイアログには、「保存」「保存しない」「キャンセル」のボタンがある。
#[test]
fn the_question_has_three_buttons() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());

    press_new_sheet(&mut launched.runner);

    for text in [SAVE, DISCARD, CANCEL] {
        assert!(has_label(&launched.runner, text), "{text}");
    }
}

// 「キャンセル」を押すと、ダイアログは閉じ、元の操作は動かない。
#[test]
fn cancelling_closes_the_question_and_does_nothing() {
    for (name, request) in requests() {
        let dir = TempDir::new().unwrap();
        let mut launched = launch(&dir, &FakeDialog::default());
        request(&mut launched.runner);

        press_answer(&mut launched.runner, CANCEL);

        assert!(!has_question(&launched.runner), "{name}");
        assert!(!did_something(&launched), "{name}");
    }
}

// Escキーは、「キャンセル」と同じである。
#[test]
fn escape_cancels_the_question() {
    for (name, request) in requests() {
        let dir = TempDir::new().unwrap();
        let mut launched = launch(&dir, &FakeDialog::default());
        request(&mut launched.runner);

        launched.runner.press_key(Key::Named(NamedKey::Escape));
        launched.runner.sync_and_update();

        assert!(!has_question(&launched.runner), "{name}");
        assert!(!did_something(&launched), "{name}");
    }
}

// 「保存しない」を押すと、ダイアログは閉じ、元の操作が動く。「開く」は開くファイルを尋ね、「新規作成」は台紙サイズのダイアログを出し、「終了」はアプリを終える。
#[test]
fn discarding_closes_the_question_and_goes_ahead() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    press_open(&mut launched.runner);
    press_answer(&mut launched.runner, DISCARD);
    assert!(!has_question(&launched.runner));
    assert_eq!(launched.dialog.open_asked(), 1);

    press_new_sheet(&mut launched.runner);
    press_answer(&mut launched.runner, DISCARD);
    assert!(!has_question(&launched.runner));
    assert!(has_label(&launched.runner, SHEET_SIZE));
    press_answer(&mut launched.runner, CANCEL);

    press_quit(&mut launched.runner);
    press_answer(&mut launched.runner, DISCARD);
    assert!(!has_question(&launched.runner));
    assert_eq!(launched.exits.get(), 1);
}

// 保存していない変更がないときは、確かめずに、元の操作が動く。
#[test]
fn leaving_without_unsaved_changes_goes_ahead_at_once() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut launched = launch(&dir, &dialog);
    press_save(&mut launched.runner);

    press_open(&mut launched.runner);
    assert_eq!(launched.dialog.open_asked(), 1);
    press_new_sheet(&mut launched.runner);
    assert!(has_label(&launched.runner, SHEET_SIZE));
    press_answer(&mut launched.runner, CANCEL);
    press_quit(&mut launched.runner);

    assert!(!has_question(&launched.runner));
    assert_eq!(launched.exits.get(), 1);
}

// ウィンドウの×ボタンが押されたとき、保存していない変更があれば、ウィンドウは閉じず、保存するかを尋ねる。
#[test]
fn closing_the_window_with_unsaved_changes_keeps_it_and_asks() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());

    let decision = launched.exit.on_close();
    launched.runner.sync_and_update();

    assert_eq!(decision, CloseDecision::KeepOpen);
    assert!(has_question(&launched.runner));
    assert_eq!(launched.exits.get(), 0);
}

// 保存していない変更がなければ、×ボタンで、ウィンドウは閉じる。
#[test]
fn closing_the_window_without_unsaved_changes_closes_it() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut launched = launch(&dir, &dialog);
    press_save(&mut launched.runner);

    let decision = launched.exit.on_close();
    launched.runner.sync_and_update();

    assert_eq!(decision, CloseDecision::Close);
    assert!(!has_question(&launched.runner));
}

// ダイアログが出ている間に×ボタンが押されても、ウィンドウは閉じず、ダイアログはそのままである。
#[test]
fn closing_the_window_while_the_question_is_shown_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    press_open(&mut launched.runner);

    let decision = launched.exit.on_close();
    launched.runner.sync_and_update();

    assert_eq!(decision, CloseDecision::KeepOpen);
    assert!(has_question(&launched.runner));
    press_answer(&mut launched.runner, DISCARD);
    assert_eq!(launched.dialog.open_asked(), 1);
    assert_eq!(launched.exits.get(), 0);
}

// ×ボタンで確かめた後に「保存しない」を押すと、アプリを終える。
#[test]
fn discarding_after_closing_the_window_ends_the_app() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    launched.exit.on_close();
    launched.runner.sync_and_update();

    press_answer(&mut launched.runner, DISCARD);

    assert_eq!(launched.exits.get(), 1);
}

fn press_q(runner: &mut TestingRunner, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("q".to_owned()),
        code: Code::KeyQ,
        modifiers,
    });
    runner.sync_and_update();
}

fn press_command_q(runner: &mut TestingRunner) {
    press_q(runner, Modifiers::META);
}

// macOSの終了のキー（MetaキーとQ、Cmd+Q）を押すと、保存していない変更があれば、保存するかを尋ねるダイアログが出る。アプリは、まだ終わらない。
#[test]
fn command_q_with_unsaved_changes_asks_first() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());

    press_command_q(&mut launched.runner);

    assert!(has_question(&launched.runner));
    assert_eq!(launched.exits.get(), 0);
}

// 保存していない変更がなければ、Cmd+Qで、確かめずにアプリを終える。
#[test]
fn command_q_without_unsaved_changes_ends_the_app_at_once() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut launched = launch(&dir, &dialog);
    press_save(&mut launched.runner);

    press_command_q(&mut launched.runner);

    assert!(!has_question(&launched.runner));
    assert_eq!(launched.exits.get(), 1);
}

// Metaキーを押さずにQを押しても、アプリは終わらない。
#[test]
fn q_without_the_meta_key_does_not_end_the_app() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut launched = launch(&dir, &dialog);
    press_save(&mut launched.runner);

    press_q(&mut launched.runner, Modifiers::empty());

    assert_eq!(launched.exits.get(), 0);
}

// 文字の入力欄（フォントサイズの欄）にフォーカスがあるときも、Cmd+Qで、保存するかを尋ねるダイアログが出る。欄には、Qの文字は入らない。
#[test]
fn command_q_in_a_focused_field_asks_and_types_nothing() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    add_sample_text(&mut launched.runner);
    focus_field(&mut launched.runner);
    let before = field_text(&launched.runner);

    press_command_q(&mut launched.runner);

    assert!(has_question(&launched.runner));
    assert_eq!(field_text(&launched.runner), before);
}

// テキストオブジェクトの文字を編集しているときも、Cmd+Qで、保存するかを尋ねるダイアログが出る。文字は変わらない。
#[test]
fn command_q_while_editing_a_text_object_asks_and_types_nothing() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    add_sample_text(&mut launched.runner);
    let before = shown_texts(&launched.runner)[0].characters.clone();

    press_command_q(&mut launched.runner);

    assert!(has_question(&launched.runner));
    assert_eq!(shown_texts(&launched.runner)[0].characters, before);
}

// Caps Lockで、Qが大文字で届いても、Cmd+Qと同じである。
#[test]
fn command_q_with_caps_lock_asks_first() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());

    launched.runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("Q".to_owned()),
        code: Code::KeyQ,
        modifiers: Modifiers::META,
    });
    launched.runner.sync_and_update();

    assert!(has_question(&launched.runner));
}

// 入力欄にフォーカスがあるときにCmd+Qで出たダイアログも、Escキーで閉じる。アプリは終わらない。
#[test]
fn escape_closes_the_question_from_command_q_in_a_focused_field() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    add_sample_text(&mut launched.runner);
    focus_field(&mut launched.runner);
    press_command_q(&mut launched.runner);

    launched.runner.press_key(Key::Named(NamedKey::Escape));
    launched.runner.sync_and_update();

    assert!(!has_question(&launched.runner));
    assert_eq!(launched.exits.get(), 0);
}

fn file_saved_then_changed(dir: &TempDir) -> (Launched, std::path::PathBuf) {
    let path = dir.path().join("sample.zine");
    let mut launched = launch(dir, &FakeDialog::answering(path.clone()));
    press_save(&mut launched.runner);
    press_add_text(&mut launched.runner);
    (launched, path)
}

fn objects_in(path: &std::path::Path) -> usize {
    read_zine(&std::fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .len()
}

fn mouse_event(name: MouseEventName, at: (f32, f32)) -> PlatformEvent {
    PlatformEvent::Mouse {
        name,
        cursor: (f64::from(at.0), f64::from(at.1)).into(),
        button: Some(MouseButton::Left),
    }
}

fn presses(centers: &[(f32, f32)]) -> Vec<PlatformEvent> {
    centers
        .iter()
        .flat_map(|center| {
            [
                mouse_event(MouseEventName::MouseDown, *center),
                mouse_event(MouseEventName::MouseUp, *center),
            ]
        })
        .collect()
}

fn send_presses(runner: &mut TestingRunner, centers: &[(f32, f32)]) {
    let mut events = presses(centers);
    let first = events.remove(0);
    runner.send_event(first);
    runner.sync_and_update();
    send_in_one_batch(runner, events);
}

fn answer_center(runner: &TestingRunner, text: &str) -> (f32, f32) {
    lowest_label(runner, text).center()
}

// 「保存」を押すと、開いているファイルに台紙が書かれ、元の操作が動く。
#[test]
fn saving_writes_the_open_file_and_goes_ahead() {
    let dir = TempDir::new().unwrap();
    let (mut launched, path) = file_saved_then_changed(&dir);
    assert_eq!(objects_in(&path), 0);

    press_quit(&mut launched.runner);
    press_answer(&mut launched.runner, SAVE);

    assert_eq!(objects_in(&path), 1);
    assert_eq!(launched.exits.get(), 1);
    assert!(!has_question(&launched.runner));
}

// 開いているファイルがないときは、「保存」で、保存先を尋ねる。選ばれた場所に書かれ、元の操作が動く。
#[test]
fn saving_a_new_sheet_asks_the_destination_and_goes_ahead() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("chosen.zine");
    let mut launched = launch(&dir, &FakeDialog::answering(path.clone()));

    press_open(&mut launched.runner);
    press_answer(&mut launched.runner, SAVE);

    assert_eq!(launched.dialog.asked(), ["無題.zine"]);
    assert_eq!(objects_in(&path), 0);
    assert_eq!(launched.dialog.open_asked(), 1);
    assert!(!has_question(&launched.runner));
}

// 保存先を尋ねるダイアログを取り消すと、元の操作は動かず、台紙は残る。次の操作は、また確かめる。
#[test]
fn cancelling_the_destination_does_not_go_ahead() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());

    press_open(&mut launched.runner);
    press_answer(&mut launched.runner, SAVE);

    assert_eq!(launched.dialog.asked().len(), 1);
    assert_eq!(launched.dialog.open_asked(), 0);
    assert_eq!(file_names(&dir), ["settings.json"]);
    assert!(!has_question(&launched.runner));
    press_open(&mut launched.runner);
    assert!(has_question(&launched.runner));
}

// 保存に失敗したときは、元の操作は動かず、台紙は残り、「保存できませんでした」と表示される。
#[test]
fn failed_save_does_not_go_ahead() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut launched = launch(&dir, &dialog);

    press_quit(&mut launched.runner);
    press_answer(&mut launched.runner, SAVE);

    assert!(says_that_the_save_failed(&launched.runner));
    assert_eq!(launched.exits.get(), 0);
    assert!(!has_question(&launched.runner));
}

// 「保存」が、描き直す前に2回続けて押されても、止まらず、元の操作は1回だけ動く。
#[test]
fn saving_twice_in_one_batch_goes_ahead_once() {
    let dir = TempDir::new().unwrap();
    let (mut launched, path) = file_saved_then_changed(&dir);
    press_quit(&mut launched.runner);
    let save = answer_center(&launched.runner, SAVE);

    send_presses(&mut launched.runner, &[save, save]);

    assert_eq!(launched.exits.get(), 1);
    assert_eq!(objects_in(&path), 1);
}

// 「保存」の後に「キャンセル」が同じ回に届いても、止まらず、保存は進む。
#[test]
fn cancel_after_saving_in_one_batch_keeps_the_save() {
    let dir = TempDir::new().unwrap();
    let (mut launched, path) = file_saved_then_changed(&dir);
    press_quit(&mut launched.runner);
    let save = answer_center(&launched.runner, SAVE);
    let cancel = answer_center(&launched.runner, CANCEL);

    send_presses(&mut launched.runner, &[save, cancel]);

    assert_eq!(launched.exits.get(), 1);
    assert_eq!(objects_in(&path), 1);
}

// 「キャンセル」の後に「保存」が同じ回に届いても、止まらず、何も保存されず、元の操作も動かない。
#[test]
fn save_after_cancelling_in_one_batch_does_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut launched, path) = file_saved_then_changed(&dir);
    press_quit(&mut launched.runner);
    let save = answer_center(&launched.runner, SAVE);
    let cancel = answer_center(&launched.runner, CANCEL);

    send_presses(&mut launched.runner, &[cancel, save]);

    assert_eq!(launched.exits.get(), 0);
    assert_eq!(objects_in(&path), 0);
    assert!(!has_question(&launched.runner));
}

// 「保存しない」が、描き直す前に2回続けて押されても、止まらず、元の操作は1回だけ動く。
#[test]
fn discarding_twice_in_one_batch_goes_ahead_once() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    press_quit(&mut launched.runner);
    let discard = answer_center(&launched.runner, DISCARD);

    send_presses(&mut launched.runner, &[discard, discard]);

    assert_eq!(launched.exits.get(), 1);
}

// 確かめている間に、別の操作のボタンが同じ回に押されても、止まらず、最初の操作だけが確かめられる。
#[test]
fn second_action_in_one_batch_is_ignored() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    let new_sheet = label_area(&launched.runner, |label| label == NEW_SHEET)
        .expect("missing the button")
        .center();
    let open = label_area(&launched.runner, |label| label == OPEN)
        .expect("missing the button")
        .center();

    send_presses(&mut launched.runner, &[new_sheet, open]);

    assert!(has_question(&launched.runner));
    press_answer(&mut launched.runner, DISCARD);
    assert!(has_label(&launched.runner, SHEET_SIZE));
    assert_eq!(launched.dialog.open_asked(), 0);
}

// 確かめるダイアログが出ている間、キーは、選択されているテキストに届かない。閉じると、また届く。
#[test]
fn keys_do_not_reach_the_selected_text_while_the_question_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    add_sample_text(&mut launched.runner);
    let before = shown_texts(&launched.runner)[0].characters.clone();

    press_new_sheet(&mut launched.runner);
    launched.runner.write_text("x");
    launched.runner.sync_and_update();

    assert_eq!(shown_texts(&launched.runner)[0].characters, before);
    press_answer(&mut launched.runner, CANCEL);
    launched.runner.write_text("y");
    launched.runner.sync_and_update();
    assert_eq!(
        shown_texts(&launched.runner)[0].characters,
        format!("{before}y")
    );
}

// 保存先を尋ねる答えが届いた後の、終了も動く。保存先は、ダイアログの答えを待つ処理の中で選ばれる。
#[test]
fn quitting_after_saving_to_a_chosen_place_ends_the_app() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("chosen.zine");
    let mut launched = launch(&dir, &FakeDialog::answering(path.clone()));

    press_quit(&mut launched.runner);
    press_answer(&mut launched.runner, SAVE);

    assert_eq!(objects_in(&path), 0);
    assert_eq!(launched.exits.get(), 1);
}

// 保存先を尋ねた後に、新しい台紙の確認から台紙サイズのダイアログが出る。
#[test]
fn new_sheet_after_saving_to_a_chosen_place_shows_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::answering(dir.path().join("chosen.zine")));

    press_new_sheet(&mut launched.runner);
    press_answer(&mut launched.runner, SAVE);

    assert!(has_label(&launched.runner, SHEET_SIZE));
}

// 台紙サイズのダイアログが出ているときに、×ボタンで確かめるダイアログが出ても、その上に出る。「保存しない」を押せて、アプリが終わる。
#[test]
fn question_from_the_close_button_is_over_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    press_new_sheet(&mut launched.runner);
    press_answer(&mut launched.runner, DISCARD);
    assert!(has_label(&launched.runner, SHEET_SIZE));

    launched.exit.on_close();
    launched.runner.sync_and_update();
    press_answer(&mut launched.runner, DISCARD);

    assert_eq!(launched.exits.get(), 1);
}
