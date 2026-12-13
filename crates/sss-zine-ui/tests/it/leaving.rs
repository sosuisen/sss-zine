use std::{cell::Cell, rc::Rc};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::AppExit;
use tempfile::TempDir;

use super::saving::{FakeDialog, press_save};
use super::sheet_view::{Area, area_of, label_area, show_sheet_with_exit};
use super::text::click;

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

pub(super) fn discard_question(runner: &mut TestingRunner) {
    if has_question(runner) {
        press_answer(runner, DISCARD);
    }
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
