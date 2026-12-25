use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::keyboard::press_with_modifiers;
use super::selection::{click_item, show_caret};
use super::sheet_view::show_sheet;
use super::text::{add_sample_text, click, items, text_areas};
use super::typing::{compose, press, shown_texts, type_characters};
use super::undo_keys::move_by;
use super::waiting::settle;

fn key_down(runner: &mut TestingRunner, key: Key, code: Code, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key,
        code,
        modifiers,
    });
    runner.sync_and_update();
}

fn press_with_shift(runner: &mut TestingRunner, key: NamedKey, code: Code) {
    key_down(runner, Key::Named(key), code, Modifiers::SHIFT);
}

fn press_with_shortcut_key(runner: &mut TestingRunner, letter: &str) {
    press_with_modifiers(runner, Key::Character(letter.to_owned()), SHORTCUT_KEY);
}

fn redo_with_shift_and_z(runner: &mut TestingRunner) {
    press_with_modifiers(
        runner,
        Key::Character("Z".to_owned()),
        SHORTCUT_KEY | Modifiers::SHIFT,
    );
}

fn press_redo(runner: &mut TestingRunner, letter: &str) {
    if cfg!(target_os = "macos") {
        redo_with_shift_and_z(runner);
    } else {
        press_with_shortcut_key(runner, letter);
    }
}

fn sheet_with_sample_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    runner
}

// 左矢印を押すと、カーソルが1文字前へ動き、打った文字はカーソルの位置に入る。パネルの項目の文字も変わる。
#[test]
fn left_arrow_moves_the_caret_back_and_typing_inserts_there() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);

    press(&mut runner, NamedKey::ArrowLeft);
    press(&mut runner, NamedKey::ArrowLeft);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(2));

    type_characters(&mut runner, "a");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキaスト");
    assert_eq!(text.cursor, Some(3));
    assert_eq!(items(&runner)[0].name, "テキaスト");
}

// 右矢印を押すと、カーソルが1文字後ろへ動く。
#[test]
fn right_arrow_moves_the_caret_forward() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    press(&mut runner, NamedKey::ArrowLeft);
    press(&mut runner, NamedKey::ArrowLeft);

    press(&mut runner, NamedKey::ArrowRight);

    assert_eq!(shown_texts(&runner)[0].cursor, Some(3));
}

// Homeを押すと、カーソルが行の先頭へ、Endを押すと、行の末尾へ動く。
#[test]
fn home_and_end_move_the_caret_to_the_ends_of_the_line() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);

    press(&mut runner, NamedKey::Home);
    type_characters(&mut runner, "a");
    press(&mut runner, NamedKey::End);
    type_characters(&mut runner, "b");

    assert_eq!(shown_texts(&runner)[0].characters, "aテキストb");
}

// Shiftを押しながら矢印を押すと、文字の範囲が選ばれて、強調して出る。文字を打つと、選んだ範囲が置き換わる。
#[test]
fn shift_with_arrows_selects_a_range_and_typing_replaces_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);

    press_with_shift(&mut runner, NamedKey::ArrowLeft, Code::ArrowLeft);
    press_with_shift(&mut runner, NamedKey::ArrowLeft, Code::ArrowLeft);
    assert_eq!(shown_texts(&runner)[0].highlights, [(2, 4)]);

    type_characters(&mut runner, "あ");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキあ");
    assert!(text.highlights.is_empty());
    assert_eq!(items(&runner)[0].name, "テキあ");
}

// Deleteを押すと、カーソルの後ろの1文字が消える。Backspaceを押すと、カーソルの前の1文字が消える。
#[test]
fn delete_and_backspace_remove_the_characters_around_the_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    press(&mut runner, NamedKey::ArrowLeft);
    press(&mut runner, NamedKey::ArrowLeft);

    press(&mut runner, NamedKey::Delete);
    assert_eq!(shown_texts(&runner)[0].characters, "テキト");

    press(&mut runner, NamedKey::Backspace);
    assert_eq!(shown_texts(&runner)[0].characters, "テト");
    assert_eq!(items(&runner)[0].name, "テト");
}

// ショートカットのキー（macOSではCmd、ほかのOSではCtrl）とAを押すと、すべての文字が選ばれる。文字を打つと、すべてが置き換わる。
#[test]
fn shortcut_key_and_a_select_all_characters_and_typing_replaces_them() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);

    press_with_shortcut_key(&mut runner, "a");
    assert_eq!(shown_texts(&runner)[0].highlights, [(0, 4)]);
    type_characters(&mut runner, "新");

    assert_eq!(shown_texts(&runner)[0].characters, "新");
    assert_eq!(items(&runner)[0].name, "新");
}

// ショートカットのキーとZを押すと、カーソルを動かした後に打った文字が取り消され、ショートカットのキーとY（macOSでは、ショートカットのキーとShiftとZ）を押すと、やり直される。
#[test]
fn shortcut_key_and_z_undo_the_last_change_and_shortcut_key_and_y_redo_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    press(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "a");

    press_with_shortcut_key(&mut runner, "z");
    assert_eq!(shown_texts(&runner)[0].characters, "テキスト");
    assert_eq!(items(&runner)[0].name, "テキスト");

    press_redo(&mut runner, "y");
    assert_eq!(shown_texts(&runner)[0].characters, "テキスaト");
    assert_eq!(items(&runner)[0].name, "テキスaト");
}

// 日本語入力の変換中の文字は、カーソルの位置に、下線つきで出る。カーソルは、その後ろに出る。パネルの項目には、出ない。
#[test]
fn composing_characters_are_shown_underlined_at_the_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    press(&mut runner, NamedKey::ArrowLeft);
    press(&mut runner, NamedKey::ArrowLeft);

    compose(&mut runner, "にほ");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキにほスト");
    assert_eq!(text.underlined, "にほ");
    assert_eq!(text.cursor, Some(4));
    assert_eq!(items(&runner)[0].name, "テキスト");
}

// 文字の範囲を選んでEnterを押すと、選んだ範囲が改行に置き換わる。右から左に選んでも、左から右に選んでも、同じである。続けて打った文字は、改行のすぐ後ろに入る。
#[test]
fn enter_over_a_selected_range_replaces_it_with_a_new_line() {
    for (caret, arrow, code, replaced, typed) in [
        (
            NamedKey::End,
            NamedKey::ArrowLeft,
            Code::ArrowLeft,
            "テキ\n",
            "テキ\nあ",
        ),
        (
            NamedKey::Home,
            NamedKey::ArrowRight,
            Code::ArrowRight,
            "\nスト",
            "\nあスト",
        ),
    ] {
        let dir = TempDir::new().unwrap();
        let mut runner = sheet_with_sample_text(&dir);
        press(&mut runner, caret);
        press_with_shift(&mut runner, arrow, code);
        press_with_shift(&mut runner, arrow, code);

        press(&mut runner, NamedKey::Enter);

        let text = &shown_texts(&runner)[0];
        assert_eq!(text.characters, replaced);
        assert!(text.highlights.is_empty());
        type_characters(&mut runner, "あ");
        assert_eq!(shown_texts(&runner)[0].characters, typed);
    }
}

// 文字の範囲を選んで日本語入力を始めると、選んだ範囲が消え、変換中の文字がその位置に出る。確定した文字が、選んだ範囲と置き換わる。右から左に選んでも、左から右に選んでも、同じである。
#[test]
fn composing_over_a_selected_range_replaces_it() {
    for (caret, arrow, code) in [
        (NamedKey::End, NamedKey::ArrowLeft, Code::ArrowLeft),
        (NamedKey::Home, NamedKey::ArrowRight, Code::ArrowRight),
    ] {
        let dir = TempDir::new().unwrap();
        let mut runner = sheet_with_sample_text(&dir);
        press(&mut runner, caret);
        press_with_shift(&mut runner, arrow, code);
        press_with_shift(&mut runner, arrow, code);
        let (kept_before, kept_after) = if arrow == NamedKey::ArrowLeft {
            ("テキ", "")
        } else {
            ("", "スト")
        };

        compose(&mut runner, "に");
        compose(&mut runner, "にほ");

        let text = &shown_texts(&runner)[0];
        assert_eq!(text.characters, format!("{kept_before}にほ{kept_after}"));
        assert_eq!(text.underlined, "にほ");
        assert!(text.highlights.is_empty());

        compose(&mut runner, "");
        type_characters(&mut runner, "日本");

        let replaced = format!("{kept_before}日本{kept_after}");
        assert_eq!(shown_texts(&runner)[0].characters, replaced);
        assert_eq!(items(&runner)[0].name, replaced);
    }
}

// 変換中にすべての文字を選んでから変換を続けても、変換中の文字だけが替わり、確定してある文字は残る。
#[test]
fn selecting_during_a_composition_keeps_the_committed_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    compose(&mut runner, "に");
    press_with_shortcut_key(&mut runner, "a");

    compose(&mut runner, "にほ");

    assert_eq!(shown_texts(&runner)[0].characters, "テキストにほ");
    assert_eq!(items(&runner)[0].name, "テキスト");
}

// パネルで別のテキストオブジェクトを選び、ハンドルをクリックすると、変換中の文字は捨てられ、カーソルは選んだテキストオブジェクトの末尾に出る。ショートカットのキーとZは、選んだテキストオブジェクトに打った文字だけを取り消す。2つ目に追加したテキストオブジェクトでも、カーソルを動かせて、変換中の文字が出る。
#[test]
fn selecting_another_text_starts_its_editing_afresh() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    add_sample_text(&mut runner);
    press(&mut runner, NamedKey::ArrowLeft);
    assert_eq!(shown_texts(&runner)[1].cursor, Some(3));
    compose(&mut runner, "にほ");
    assert_eq!(shown_texts(&runner)[1].underlined, "にほ");

    click_item(&mut runner, 1);
    show_caret(&mut runner);

    let texts = shown_texts(&runner);
    assert_eq!(texts[0].cursor, Some(4));
    assert_eq!(texts[1].characters, "テキスト");
    assert_eq!(texts[1].underlined, "");
    assert_eq!(texts[1].cursor, None);

    type_characters(&mut runner, "下");
    assert_eq!(shown_texts(&runner)[0].characters, "テキスト下");
    press_with_shortcut_key(&mut runner, "z");
    let texts = shown_texts(&runner);
    assert_eq!(texts[0].characters, "テキスト");
    assert_eq!(texts[1].characters, "テキスト");
}

// Ctrlを押しながら打った、A、C、X、V、Z、Y以外の文字は、テキストオブジェクトに入らない。Shiftも押していても、同じである。
#[test]
fn other_letters_typed_with_the_control_key_are_not_added() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);

    key_down(
        &mut runner,
        Key::Character("B".to_owned()),
        Code::KeyB,
        Modifiers::CONTROL | Modifiers::SHIFT,
    );
    key_down(
        &mut runner,
        Key::Character("s".to_owned()),
        Code::KeyS,
        Modifiers::CONTROL,
    );

    assert_eq!(shown_texts(&runner)[0].characters, "テキスト");
    assert_eq!(items(&runner)[0].name, "テキスト");
}

// パネルで別のテキストオブジェクトを選ぶクリックと、文字のキーが、描き直す前にまとめて届いても、前のテキストオブジェクトの文字は、新しく選んだテキストオブジェクトに入らない。キーは捨てられ、カーソルは出ない。
#[test]
fn key_in_the_same_batch_as_selecting_another_text_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    add_sample_text(&mut runner);
    type_characters(&mut runner, "上");
    let lower = items(&runner)[1].area.center();
    let mouse = |name| PlatformEvent::Mouse {
        name,
        cursor: (f64::from(lower.0), f64::from(lower.1)).into(),
        button: Some(MouseButton::Left),
    };
    runner.send_event(mouse(MouseEventName::MouseDown));
    runner.sync_and_update();

    runner.send_event(mouse(MouseEventName::MouseUp));
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("x".to_owned()),
        code: Code::KeyX,
        modifiers: Modifiers::default(),
    });
    settle(&mut runner);

    let texts = shown_texts(&runner);
    assert_eq!(texts[0].characters, "テキスト");
    assert_eq!(texts[0].cursor, None);
    assert_eq!(texts[1].characters, "テキスト上");
}

// 台紙の上の別のテキストオブジェクトを押すことと、日本語入力の変換の始まりが、描き直す前にまとめて届いても、どちらのテキストオブジェクトの文字も変わらない。前のテキストオブジェクトで範囲を選んでいたときである。
#[test]
fn composition_in_the_same_batch_as_pressing_another_text_changes_no_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    let below = text_areas(&runner)[0].center();
    add_sample_text(&mut runner);
    type_characters(&mut runner, "上");
    move_by(&mut runner, (0., 150.));
    let above = text_areas(&runner)
        .into_iter()
        .map(|area| area.center())
        .find(|center| (center.1 - below.1).abs() > 100.)
        .unwrap();
    click(&mut runner, above);
    press_with_shift(&mut runner, NamedKey::Home, Code::Home);
    assert!(
        shown_texts(&runner)
            .iter()
            .any(|text| !text.highlights.is_empty())
    );

    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: (f64::from(below.0), f64::from(below.1)).into(),
        button: Some(MouseButton::Left),
    });
    runner.send_event(PlatformEvent::ImePreedit {
        name: ImeEventName::Preedit,
        text: "に".to_owned(),
        cursor: None,
    });
    settle(&mut runner);

    let names: Vec<String> = items(&runner).into_iter().map(|item| item.name).collect();
    assert_eq!(names, ["テキスト上", "テキスト"]);
}

// ショートカットのキーでない修飾キー（macOSではCtrl、ほかのOSではWindowsキー）を押しながら、A、C、X、V、Z、Yを打っても、文字は入らず、操作としても働かない。
#[test]
fn shortcut_letters_with_the_other_modifier_key_do_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    let other_key = if SHORTCUT_KEY == Modifiers::META {
        Modifiers::CONTROL
    } else {
        Modifiers::META
    };

    for (letter, code) in [
        ("a", Code::KeyA),
        ("c", Code::KeyC),
        ("x", Code::KeyX),
        ("v", Code::KeyV),
        ("z", Code::KeyZ),
        ("y", Code::KeyY),
    ] {
        key_down(
            &mut runner,
            Key::Character(letter.to_owned()),
            code,
            other_key,
        );
    }

    let texts = shown_texts(&runner);
    assert_eq!(texts[0].characters, "テキスト");
    assert_eq!(texts[0].highlights, []);
    assert_eq!(items(&runner)[0].name, "テキスト");
}

// Caps Lockを入れていても、Shiftを押していても、ショートカットのキーとZ、Y、Aは、操作として働く。大文字は、テキストオブジェクトに入らない。ショートカットのキーとShiftとZは、やり直しである。
#[test]
fn uppercase_letters_with_the_shortcut_key_work_as_operations() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    press(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "a");

    press_with_shortcut_key(&mut runner, "Z");
    assert_eq!(shown_texts(&runner)[0].characters, "テキスト");
    redo_with_shift_and_z(&mut runner);
    assert_eq!(shown_texts(&runner)[0].characters, "テキスaト");

    press_with_shortcut_key(&mut runner, "Z");
    press_redo(&mut runner, "Y");
    assert_eq!(shown_texts(&runner)[0].characters, "テキスaト");

    press_with_shortcut_key(&mut runner, "A");
    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキスaト");
    assert_eq!(text.highlights, [(0, 5)]);
    assert_eq!(items(&runner)[0].name, "テキスaト");
}

pub(super) const ONE_CHARACTER_EACH: [&str; 6] = [
    "q\u{301}",
    "あ\u{3099}",
    "👨\u{200d}👩\u{200d}👧",
    "🇯🇵",
    "\u{1100}\u{1161}\u{11a8}",
    "葛\u{e0100}",
];

fn utf16_length(text: &str) -> usize {
    text.encode_utf16().count()
}

// 1つの字として数える並び（結合文字、ゼロ幅接合子でつないだ絵文字、国旗、ハングルの字母、異体字セレクタ）は、左矢印でも右矢印でも、1回で並び全体を越える。
#[test]
fn arrows_move_the_caret_over_one_whole_character() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_sample_text(&dir);
    type_characters(&mut runner, &ONE_CHARACTER_EACH.concat());
    let starts: Vec<usize> = ONE_CHARACTER_EACH
        .iter()
        .scan(utf16_length("テキスト"), |end, sequence| {
            *end += utf16_length(sequence);
            Some(*end)
        })
        .collect();

    let mut back = Vec::new();
    for _ in ONE_CHARACTER_EACH {
        press(&mut runner, NamedKey::ArrowLeft);
        back.push(shown_texts(&runner)[0].cursor.unwrap());
    }
    let mut forward = Vec::new();
    for _ in ONE_CHARACTER_EACH {
        press(&mut runner, NamedKey::ArrowRight);
        forward.push(shown_texts(&runner)[0].cursor.unwrap());
    }

    let mut expected_back: Vec<usize> = starts[..starts.len() - 1].to_vec();
    expected_back.insert(0, utf16_length("テキスト"));
    expected_back.reverse();
    assert_eq!(back, expected_back);
    assert_eq!(forward, starts);
}

// Backspaceは、カーソルの前の並びを、Deleteは、カーソルの後ろの並びを、1回で丸ごと消す。並びの一部だけが残ることはない。
#[test]
fn backspace_and_delete_remove_one_whole_character() {
    for sequence in ONE_CHARACTER_EACH {
        let dir = TempDir::new().unwrap();
        let mut runner = sheet_with_sample_text(&dir);
        type_characters(&mut runner, &format!("{sequence}あ{sequence}"));

        press(&mut runner, NamedKey::Backspace);
        assert_eq!(
            shown_texts(&runner)[0].characters,
            format!("テキスト{sequence}あ"),
            "{sequence:?}"
        );
        press(&mut runner, NamedKey::ArrowLeft);
        press(&mut runner, NamedKey::ArrowLeft);
        press(&mut runner, NamedKey::Delete);
        assert_eq!(
            shown_texts(&runner)[0].characters,
            "テキストあ",
            "{sequence:?}"
        );
    }
}
