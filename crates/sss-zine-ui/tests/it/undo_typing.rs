use std::error::Error;

use freya::prelude::*;
use freya_clipboard::{clipboard::Clipboard, copypasta::ClipboardProvider};
use freya_core::prelude::GlobalContexts;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::format_dialog::{press_choice, show_with_text};
use super::saving::{FakeDialog, show};
use super::sheet_view::sheet_area;
use super::text::{click, items, press_add_text, text_areas};
use super::typing::{compose, press, shown_texts, type_characters};
use super::undo_keys::{assert_frame, characters, move_by, redo, undo, with_text};
use super::{SHORTCUT_KEY, keyboard, selection::frame_areas};

fn with_empty_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show(dir, &FakeDialog::default());
    press_add_text(&mut runner);
    runner
}

fn type_each(runner: &mut TestingRunner, characters: &str) {
    for character in characters.chars() {
        type_characters(runner, &character.to_string());
    }
}

fn commit(runner: &mut TestingRunner, composing: &str, committed: &str) {
    compose(runner, composing);
    compose(runner, "");
    type_characters(runner, committed);
}

fn press_with_control(runner: &mut TestingRunner, characters: &str) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(characters.to_owned()),
        code: Code::Unidentified,
        modifiers: Modifiers::CONTROL,
    });
    runner.sync_and_update();
}

fn commit_with_control(runner: &mut TestingRunner, composing: &str, committed: &str) {
    compose(runner, composing);
    compose(runner, "");
    press_with_control(runner, committed);
}

fn check_undos(runner: &mut TestingRunner, mut texts: Vec<&str>) {
    let last = texts.pop().unwrap();
    assert_eq!(characters(runner), last);
    for expected in texts.iter().rev() {
        undo(runner);
        assert_eq!(characters(runner), *expected);
    }
    for expected in texts.iter().skip(1).chain([&last]) {
        redo(runner);
        assert_eq!(characters(runner), *expected);
    }
}

// 空白を打つと、そこまでの文字が、取り消しの1回になる。「hello world」は、取り消すたびに「hello 」、空の順に戻り、やり直すと、同じ順に進む。全角の空白と改行も、同じである。
#[test]
fn a_space_or_a_new_line_ends_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "hello world");
    check_undos(&mut runner, vec!["", "hello ", "hello world"]);

    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "あ\u{3000}い");
    press(&mut runner, NamedKey::Enter);
    type_each(&mut runner, "う");
    check_undos(
        &mut runner,
        vec!["", "あ\u{3000}", "あ\u{3000}い\n", "あ\u{3000}い\nう"],
    );
}

// 日本語入力で確定するたびに、取り消しの1回になる。
#[test]
fn each_commit_of_the_input_method_is_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    commit(&mut runner, "にほん", "日本");
    commit(&mut runner, "ご", "語");
    type_each(&mut runner, "a");

    check_undos(&mut runner, vec!["", "日本", "日本語", "日本語a"]);
}

// Ctrlを押したまま確定した文字も、すべてテキストに入り、確定するたびに取り消しの1回になる。Microsoft IMEのCtrl+Mの確定である。
#[test]
fn each_commit_with_control_held_enters_whole_as_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    commit_with_control(&mut runner, "にほん", "日本");
    commit_with_control(&mut runner, "ご", "語");
    type_each(&mut runner, "a");

    check_undos(&mut runner, vec!["", "日本", "日本語", "日本語a"]);
}

// 変換中にCtrlと文字のキーを押しても、その文字は入らない。そのあとCtrlを押したまま確定した文字は、すべて入る。
#[test]
fn a_key_with_control_held_during_a_composition_keeps_the_commit_after_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    compose(&mut runner, "にほん");
    press_with_control(&mut runner, "z");
    compose(&mut runner, "");
    press_with_control(&mut runner, "日本");

    assert_eq!(characters(&runner), "日本");
}

// 変換をやめたあとに、Ctrlを押してから打ったCtrlと文字のキーは、確定ではないので、テキストに入らない。
#[test]
fn a_character_with_control_held_after_a_cancelled_composition_does_not_enter_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    compose(&mut runner, "にほ");
    compose(&mut runner, "");
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Control),
        code: Code::ControlLeft,
        modifiers: Modifiers::CONTROL,
    });
    runner.sync_and_update();
    press_with_control(&mut runner, "'");

    assert_eq!(characters(&runner), "");
}

// 選んだ範囲を、日本語入力で確定した文字に置き換えると、取り消しの1回で、選ぶ前の文字に戻る。やり直すと、置き換えた文字に進む。
#[test]
fn replacing_a_selected_range_with_a_commit_is_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "abc");
    keyboard::press_with_modifiers(&mut runner, Key::Character("a".to_owned()), SHORTCUT_KEY);
    commit(&mut runner, "にほん", "日本");
    type_each(&mut runner, "d");

    check_undos(&mut runner, vec!["", "abc", "日本", "日本d"]);
}

// 選んだ範囲を、Enterで改行に置き換えると、取り消しの1回で、選ぶ前の文字に戻る。やり直すと、置き換えた改行に進む。
#[test]
fn replacing_a_selected_range_with_a_new_line_is_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "abc");
    keyboard::press_with_modifiers(
        &mut runner,
        Key::Named(NamedKey::ArrowLeft),
        Modifiers::SHIFT,
    );
    press(&mut runner, NamedKey::Enter);

    check_undos(&mut runner, vec!["", "abc", "ab\n"]);
}

// 選んだ範囲の上で始めた変換をやめると、選んだ範囲は消えたままである。取り消すと、元の文字に戻る。
#[test]
fn cancelled_composition_over_a_selected_range_leaves_it_removed_until_undo() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "abc");
    keyboard::press_with_modifiers(
        &mut runner,
        Key::Named(NamedKey::ArrowLeft),
        Modifiers::SHIFT,
    );
    compose(&mut runner, "に");
    compose(&mut runner, "");

    check_undos(&mut runner, vec!["", "abc", "ab"]);
}

// 日本語入力の変換をやめた後に、キーで打った文字は、確定した文字ではないので、次の文字と同じまとまりになる。
#[test]
fn character_typed_after_a_cancelled_composition_does_not_end_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    compose(&mut runner, "に");
    compose(&mut runner, "");
    for (letter, code) in [("a", Code::KeyA), ("b", Code::KeyB)] {
        runner.send_event(PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyDown,
            key: Key::Character(letter.to_owned()),
            code,
            modifiers: Modifiers::empty(),
        });
        runner.sync_and_update();
    }

    check_undos(&mut runner, vec!["", "ab"]);
}

// 打つことと消すことが切り替わると、まとまりが分かれる。続けて消した文字は、1回で戻る。
#[test]
fn switching_between_typing_and_deleting_ends_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "abc");
    press(&mut runner, NamedKey::Backspace);
    press(&mut runner, NamedKey::Backspace);
    type_each(&mut runner, "d");

    check_undos(&mut runner, vec!["", "abc", "a", "ad"]);
}

// 左の矢印、Shiftと左の矢印、Home、ショートカットのキーとHomeでカーソルを動かすと、まとまりが分かれる。動かないキーでは、分かれない。
#[test]
fn moving_the_caret_with_a_key_ends_a_chunk() {
    for (key, modifiers, typed) in [
        (NamedKey::ArrowLeft, Modifiers::empty(), "xayb"),
        (NamedKey::ArrowLeft, Modifiers::SHIFT, "xay"),
        (NamedKey::Home, Modifiers::empty(), "yxab"),
        (NamedKey::Home, SHORTCUT_KEY, "yxab"),
    ] {
        let dir = TempDir::new().unwrap();
        let mut runner = with_empty_text(&dir);
        type_each(&mut runner, "xab");
        keyboard::press_with_modifiers(&mut runner, Key::Named(key), modifiers);
        type_each(&mut runner, "y");
        assert_eq!(characters(&runner), typed, "{key:?} {modifiers:?}");

        undo(&mut runner);
        assert_eq!(characters(&runner), "xab", "{key:?} {modifiers:?}");
        undo(&mut runner);
        assert_eq!(characters(&runner), "", "{key:?} {modifiers:?}");
    }

    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "ab");
    press(&mut runner, NamedKey::ArrowRight);
    type_each(&mut runner, "c");
    check_undos(&mut runner, vec!["", "abc"]);
}

// クリックかドラッグでカーソルを動かすと、まとまりが分かれる。
#[test]
fn moving_the_caret_with_the_pointer_ends_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "abc");
    let area = text_areas(&runner)[0];
    click(&mut runner, (area.left + 2., area.top + 10.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));
    type_each(&mut runner, "d");
    check_undos(&mut runner, vec!["", "abc", "dabc"]);

    let (start, end) = ((area.left + 2., area.top + 10.), area.top + 10.);
    super::dragging::drag(&mut runner, start, (area.right() - 2., end));
    type_each(&mut runner, "e");
    check_undos(&mut runner, vec!["", "abc", "dabc", "e"]);
}

// カーソルを隠した後、テキストの中をクリックしてカーソルを別の所に出すと、まとまりが分かれる。
#[test]
fn showing_the_caret_at_another_place_ends_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "abc");
    super::selection::click_item(&mut runner, 0);
    assert_eq!(shown_texts(&runner)[0].cursor, None);

    let area = text_areas(&runner)[0];
    click(&mut runner, (area.left + 2., area.top + 10.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));
    type_each(&mut runner, "d");

    check_undos(&mut runner, vec!["", "abc", "dabc"]);
}

struct OwnClipboard(String);

impl ClipboardProvider for OwnClipboard {
    fn get_contents(&mut self) -> Result<String, Box<dyn Error + Send + Sync>> {
        Ok(self.0.clone())
    }

    fn set_contents(&mut self, contents: String) -> Result<(), Box<dyn Error + Send + Sync>> {
        self.0 = contents;
        Ok(())
    }
}

// 切り取りと貼り付けは、それぞれ、取り消しの1回になる。続けて消したり打ったりしても、同じ段にならない。
#[test]
fn cutting_and_pasting_each_end_a_chunk() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    GlobalContexts::get().insert_context(Clipboard::create(Some(Box::new(OwnClipboard(
        String::new(),
    )))));
    let shortcut = |runner: &mut TestingRunner, letter: &str| {
        let key = Key::Character(letter.to_owned());
        keyboard::press_with_modifiers(runner, key, SHORTCUT_KEY);
    };
    type_each(&mut runner, "abcd");
    keyboard::press_with_modifiers(
        &mut runner,
        Key::Named(NamedKey::ArrowLeft),
        Modifiers::SHIFT,
    );
    shortcut(&mut runner, "x");
    press(&mut runner, NamedKey::Backspace);
    shortcut(&mut runner, "v");
    shortcut(&mut runner, "v");
    type_each(&mut runner, "e");

    check_undos(
        &mut runner,
        vec!["", "abcd", "abc", "ab", "abd", "abdd", "abdde"],
    );
}

// 取り消しとやり直しで文字が替わると、カーソルは、替わった所の終わりに出る。続けて打った文字は、そこに入る。
#[test]
fn caret_stands_at_the_end_of_the_change_after_undo_and_redo() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    let cursor = |runner: &TestingRunner| shown_texts(runner)[0].cursor;
    type_each(&mut runner, "ab");
    press(&mut runner, NamedKey::ArrowLeft);
    type_each(&mut runner, "xyz");
    press(&mut runner, NamedKey::Home);

    undo(&mut runner);
    assert_eq!(characters(&runner), "ab");
    assert_eq!(cursor(&runner), Some(1));
    redo(&mut runner);
    assert_eq!(characters(&runner), "axyzb");
    assert_eq!(cursor(&runner), Some(4));
    undo(&mut runner);
    type_each(&mut runner, "c");
    assert_eq!(characters(&runner), "acb");
    assert_eq!(items(&runner)[0].name, "acb");
}

// 取り消しで戻った絵文字の途中には、カーソルは出ない。
#[test]
fn caret_after_undo_is_not_inside_a_character() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    let (family, man) = ("👨\u{200d}👩\u{200d}👧", "👨\u{200d}👩\u{200d}👦");
    type_characters(&mut runner, family);
    keyboard::press_with_modifiers(&mut runner, Key::Character("a".to_owned()), SHORTCUT_KEY);
    type_characters(&mut runner, man);
    undo(&mut runner);

    assert_eq!(characters(&runner), family);
    let end = family.encode_utf16().count();
    assert_eq!(shown_texts(&runner)[0].cursor, Some(end));
}

// 打った文字を取り消してから太字にすると、やり直しても、文字は戻らない。次の取り消しは太字を戻し、その次の取り消しは、残っている文字のまとまりを消す。
#[test]
fn redo_brings_no_characters_back_after_a_new_change() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let is_bold = |runner: &TestingRunner| {
        super::typing::shown_text_objects(runner, |shown| shown.text.is_bold())[0]
    };
    type_each(&mut runner, " b");
    undo(&mut runner);
    assert_eq!(characters(&runner), "テキスト ");
    press_choice(&mut runner, "太字");
    assert!(is_bold(&runner));

    redo(&mut runner);
    assert_eq!(characters(&runner), "テキスト ");
    assert!(is_bold(&runner));
    undo(&mut runner);
    assert_eq!(characters(&runner), "テキスト ");
    assert!(!is_bold(&runner));
    undo(&mut runner);
    assert_eq!(characters(&runner), "");
}

// テキストを動かしてから打った文字を、文字と移動の順に取り消すと、やり直しは、移動、文字の順に戻す。やり直すキーの間に、CtrlやShiftを離しても、離さなくても、同じである。
#[test]
fn redo_brings_the_move_and_then_the_character_back() {
    let y = if cfg!(target_os = "macos") { "Z" } else { "y" };
    let shift_z = SHORTCUT_KEY | Modifiers::SHIFT;
    let y_modifiers = if y == "Z" { shift_z } else { SHORTCUT_KEY };
    for (letter, modifiers, is_held) in [
        (y, y_modifiers, false),
        ("Z", shift_z, false),
        ("Z", shift_z, true),
    ] {
        let dir = TempDir::new().unwrap();
        let mut runner = with_text(&dir);
        let before = frame_areas(&runner)[0];
        move_by(&mut runner, (20., 30.));
        let after = frame_areas(&runner)[0];
        type_each(&mut runner, "b");
        undo(&mut runner);
        undo(&mut runner);
        assert_frame(&runner, before);
        assert_eq!(characters(&runner), "テキスト");

        let key = Key::Character(letter.to_owned());
        let times = if is_held { 2 } else { 1 };
        let press = |runner: &mut TestingRunner| {
            keyboard::press_times_with_modifiers(runner, &key, modifiers, times);
            super::waiting::settle(runner);
        };
        press(&mut runner);
        assert_frame(&runner, after);
        if !is_held {
            assert_eq!(characters(&runner), "テキスト");
            press(&mut runner);
        }
        assert_eq!(characters(&runner), "テキストb");
    }
}

// テキストを足して文字を打ち、テキストがなくなるまで取り消しても、やり直すと、テキストも文字も戻る。
#[test]
fn redo_brings_back_a_text_with_its_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_empty_text(&dir);
    type_each(&mut runner, "abc");
    undo(&mut runner);
    assert_eq!(characters(&runner), "");
    undo(&mut runner);
    assert!(items(&runner).is_empty());

    redo(&mut runner);
    assert_eq!(characters(&runner), "");
    redo(&mut runner);
    assert_eq!(characters(&runner), "abc");
    assert_eq!(shown_texts(&runner)[0].cursor, Some(3));
    type_each(&mut runner, "d");
    assert_eq!(characters(&runner), "abcd");
}

struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % end
    }
}

fn act(runner: &mut TestingRunner, action: u32) {
    if items(runner).is_empty() {
        redo(runner);
        return;
    }
    match action {
        0..=3 => type_each(runner, ["a", " ", "あ", "👨\u{200d}👩"][action as usize]),
        4 => press(runner, NamedKey::Backspace),
        5 => press(runner, NamedKey::Delete),
        6 => press(runner, NamedKey::ArrowLeft),
        7 => press(runner, NamedKey::Home),
        8 => commit(runner, "に", "日"),
        9 => {
            let sheet = sheet_area(runner);
            let is_left = frame_areas(runner)[0].left < sheet.center().0;
            move_by(runner, (if is_left { 10. } else { -10. }, 0.));
        }
        10 => {
            press_choice(runner, "太字");
            let inside = text_areas(runner)[0].center();
            click(runner, inside);
        }
        11 | 12 => undo(runner),
        _ => redo(runner),
    }
}

// 文字の入力、削除、変換の確定、カーソルの移動、枠の移動、太字、取り消し、やり直しを、でたらめな順に行っても、台紙に出る文字は、いつも、パネルの項目の文字と同じである。最後にすべて取り消し、同じ回数やり直すと、最後の文字に戻る。
#[test]
fn shown_characters_are_always_those_of_the_object() {
    for seed in 1..=4 {
        let dir = TempDir::new().unwrap();
        let mut runner = show_with_text(&dir, &FakeDialog::default());
        let mut random = Random(seed * 7919);
        let mut done = Vec::new();
        for _ in 0..50 {
            let action = random.below(15);
            done.push(action);
            act(&mut runner, action);
            let shown: Vec<String> = shown_texts(&runner)
                .into_iter()
                .map(|text| text.characters)
                .collect();
            let names: Vec<String> = items(&runner).into_iter().map(|item| item.name).collect();
            assert_eq!(shown, names, "{seed} {done:?}");
        }
        while items(&runner).is_empty() {
            redo(&mut runner);
        }

        let last = characters(&runner);
        let mut undone = 0;
        while !items(&runner).is_empty() {
            undo(&mut runner);
            undone += 1;
            assert!(undone <= 100, "{seed} {done:?}");
        }
        for _ in 0..undone {
            redo(&mut runner);
        }
        assert_eq!(characters(&runner), last, "{seed} {done:?}");
    }
}
