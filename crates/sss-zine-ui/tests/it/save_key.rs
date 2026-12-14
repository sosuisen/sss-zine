use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, MenuBar};
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::font_size::{field_text, focus_field};
use super::leaving::{has_question, press_quit};
use super::saving::{FakeDialog, show};
use super::sheet_view::{show_sheet_with_menu_bar, start_with_dialogs};
use super::text::add_sample_text;
use super::typing::shown_texts;

fn press_s(runner: &mut TestingRunner, modifiers: Modifiers) {
    press_letter(runner, "s", modifiers);
}

fn press_letter(runner: &mut TestingRunner, letter: &str, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(letter.to_owned()),
        code: Code::KeyS,
        modifiers,
    });
    runner.poll_n(Duration::from_millis(1), 3);
}

// メニューバーがないとき、Ctrl+S（macOSではCmd+S）で、台紙を保存する。
#[test]
fn shortcut_key_and_s_save_the_sheet() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(path.exists());
}

// 入力欄にフォーカスがあるときも、Ctrl+Sで台紙を保存する。欄に「s」は入らない。
#[test]
fn shortcut_key_and_s_save_the_sheet_from_a_focused_field() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    focus_field(&mut runner);
    let before = field_text(&runner);

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(path.exists());
    assert_eq!(field_text(&runner), before);
}

// テキストの編集中も、Ctrl+Sで台紙を保存する。テキストに「s」は入らない。
#[test]
fn shortcut_key_and_s_save_the_sheet_while_editing_a_text_object() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    let before = shown_texts(&runner)[0].characters.clone();

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(path.exists());
    assert_eq!(shown_texts(&runner)[0].characters, before);
}

// メニューバーがあるときは、キーでは保存しない。メニューバーの「保存」のキーが受けるので、2回保存しない。
#[test]
fn shortcut_key_and_s_do_not_save_with_a_menu_bar() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        dialog.dialogs(),
        AppExit::new(|| ()),
        MenuBar::new(),
    );

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(dialog.asked().is_empty());
}

// 保存するかを尋ねている間は、Ctrl+Sは何もしない。
#[test]
fn shortcut_key_and_s_do_nothing_while_the_question_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_quit(&mut runner);
    assert!(has_question(&runner));

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(dialog.asked().is_empty());
    assert!(has_question(&runner));
}

// ショートカットのキーを押さずにSを押しても、保存しない。
#[test]
fn s_without_the_shortcut_key_does_not_save() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);

    press_s(&mut runner, Modifiers::empty());

    assert!(dialog.asked().is_empty());
}

// 台紙を作る前は、Ctrl+Sは何もしない。
#[test]
fn shortcut_key_and_s_do_nothing_before_the_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = start_with_dialogs(dir.path(), (1024., 768.), 1., dialog.dialogs());
    runner.sync_and_update();

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(dialog.asked().is_empty());
}

// Caps Lockが入っていて、Ctrl+Sが大文字の「S」で届いても、台紙を保存する。
#[test]
fn shortcut_key_and_s_save_the_sheet_with_caps_lock_on() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);

    press_letter(&mut runner, "S", SHORTCUT_KEY);

    assert!(path.exists());
}

// Shiftを押しながらCtrl+Sを押しても、保存しない。
#[test]
fn shift_and_shortcut_key_and_s_do_not_save() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);

    press_letter(&mut runner, "S", SHORTCUT_KEY | Modifiers::SHIFT);

    assert!(dialog.asked().is_empty());
}

// 保存する変更がないときは、Ctrl+Sは何もしない。ファイルを書き直さない。
#[test]
fn shortcut_key_and_s_do_nothing_without_unsaved_changes() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);
    press_s(&mut runner, SHORTCUT_KEY);
    std::fs::remove_file(&path).unwrap();

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(!path.exists());
    assert_eq!(dialog.asked().len(), 1);
}
