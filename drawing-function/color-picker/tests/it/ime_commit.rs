use std::time::Duration;

use color_picker::{TextField, is_field_key};
use freya::prelude::*;
use freya_testing::prelude::*;

use crate::panel::WINDOW;

fn field() -> TestingRunner {
    let (mut runner, ()) = TestingRunner::new(
        || {
            let text = use_state(String::new);
            rect().expanded().child(TextField::new(
                Input::new(text)
                    .width(Size::px(200.))
                    .on_pre_key_down(is_field_key),
            ))
        },
        WINDOW.into(),
        |_| {},
        1.,
    );
    let center = runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::TextInput).then(|| {
                let center = node.layout().area.center();
                (f64::from(center.x), f64::from(center.y))
            })
        })
        .expect("the field is shown");
    runner.click_cursor(center);
    settle(&mut runner);
    runner
}

fn settle(runner: &mut TestingRunner) {
    runner.poll(Duration::from_millis(5), Duration::from_millis(50));
}

fn shown_text(runner: &TestingRunner) -> String {
    runner
        .find(|_, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::TextInput)
                .then(|| accessibility.builder.label().unwrap_or_default().to_owned())
        })
        .expect("the field is shown")
}

fn compose(runner: &mut TestingRunner, characters: &str) {
    runner.send_event(PlatformEvent::ImePreedit {
        name: ImeEventName::Preedit,
        text: characters.to_owned(),
        cursor: None,
    });
    settle(runner);
}

fn press_with_control(runner: &mut TestingRunner, characters: &str) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(characters.to_owned()),
        code: Code::Unidentified,
        modifiers: Modifiers::CONTROL,
    });
    settle(runner);
}

// 日本語入力の変換をCtrlを押したまま確定すると、確定した文字がすべて入力欄に入る。Microsoft IMEのCtrl+Mの確定である。
#[test]
fn text_committed_with_control_held_enters_the_field_whole() {
    let mut runner = field();
    compose(&mut runner, "にほん");
    compose(&mut runner, "");
    press_with_control(&mut runner, "日本");
    assert_eq!(shown_text(&runner), "日本");
}

// 変換をしていないときのCtrlと文字のキーは、キーの場所が分からなくても、入力欄に入らない。
#[test]
fn a_character_with_control_held_and_no_composition_does_not_enter_the_field() {
    let mut runner = field();
    press_with_control(&mut runner, "'");
    assert_eq!(shown_text(&runner), "");
}

// 変換中にCtrlと文字のキーを押しても、そのあとCtrlを押したまま確定した文字は、すべて入力欄に入る。
#[test]
fn a_key_with_control_held_during_a_composition_keeps_the_commit_after_it() {
    let mut runner = field();
    compose(&mut runner, "にほん");
    press_with_control(&mut runner, "z");
    compose(&mut runner, "");
    press_with_control(&mut runner, "日本");
    assert_eq!(shown_text(&runner), "日本");
}

// 変換をやめたあとに、Ctrlを押してから打ったCtrlと文字のキーは、確定ではないので、入力欄に入らない。
#[test]
fn a_character_with_control_held_after_a_cancelled_composition_does_not_enter_the_field() {
    let mut runner = field();
    compose(&mut runner, "にほ");
    compose(&mut runner, "");
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Control),
        code: Code::ControlLeft,
        modifiers: Modifiers::CONTROL,
    });
    settle(&mut runner);
    press_with_control(&mut runner, "'");
    assert_eq!(shown_text(&runner), "");
}

// 変換の終わりに空の変換中の文字が2回届いても、そのあとCtrlを押したまま確定した文字は、すべて入力欄に入る。LinuxのXIMで起きる。
#[test]
fn text_committed_with_control_held_after_two_empty_compositions_enters_the_field() {
    let mut runner = field();
    compose(&mut runner, "にほん");
    compose(&mut runner, "");
    compose(&mut runner, "");
    press_with_control(&mut runner, "日本");
    assert_eq!(shown_text(&runner), "日本");
}

fn press(runner: &mut TestingRunner, key: Key, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key,
        code: Code::Unidentified,
        modifiers,
    });
    settle(runner);
}

fn field_with(text: &str) -> TestingRunner {
    let mut runner = field();
    press(
        &mut runner,
        Key::Character(text.to_owned()),
        Modifiers::empty(),
    );
    assert_eq!(shown_text(&runner), text);
    runner
}

// 入力欄で文字の範囲を選んで日本語入力を始めると、選んだ範囲が消える。確定した文字が、選んだ範囲と置き換わる。右から左に選んでも、左から右に選んでも、同じである。
#[test]
fn composing_over_a_selected_range_replaces_it() {
    for (caret, arrow, kept, replaced) in [
        (NamedKey::End, NamedKey::ArrowLeft, "テキ", "テキ日本"),
        (NamedKey::Home, NamedKey::ArrowRight, "スト", "日本スト"),
    ] {
        let mut runner = field_with("テキスト");
        press(&mut runner, Key::Named(caret), Modifiers::empty());
        press(&mut runner, Key::Named(arrow), Modifiers::SHIFT);
        press(&mut runner, Key::Named(arrow), Modifiers::SHIFT);

        compose(&mut runner, "に");
        compose(&mut runner, "にほん");
        assert_eq!(shown_text(&runner), kept);

        compose(&mut runner, "");
        press(
            &mut runner,
            Key::Character("日本".to_owned()),
            Modifiers::empty(),
        );
        assert_eq!(shown_text(&runner), replaced);
    }
}

// 範囲を選ばずに日本語入力を始めても、入力欄の文字は消えない。確定した文字は、カーソルの位置に入る。
#[test]
fn composing_without_a_selected_range_removes_nothing() {
    let mut runner = field_with("テキスト");
    press(
        &mut runner,
        Key::Named(NamedKey::ArrowLeft),
        Modifiers::empty(),
    );

    compose(&mut runner, "に");
    assert_eq!(shown_text(&runner), "テキスト");

    compose(&mut runner, "");
    press(
        &mut runner,
        Key::Character("日".to_owned()),
        Modifiers::empty(),
    );
    assert_eq!(shown_text(&runner), "テキス日ト");
}

// 選んだ範囲の上で始めた変換をやめると、選んだ範囲は消えたままである。次に範囲を選ばずに始めた変換では、何も消えない。
#[test]
fn cancelled_composition_over_a_selected_range_leaves_it_removed() {
    let mut runner = field_with("テキスト");
    press(
        &mut runner,
        Key::Named(NamedKey::ArrowLeft),
        Modifiers::SHIFT,
    );

    compose(&mut runner, "に");
    compose(&mut runner, "");
    assert_eq!(shown_text(&runner), "テキス");

    compose(&mut runner, "に");
    compose(&mut runner, "");
    assert_eq!(shown_text(&runner), "テキス");
}

// 範囲を選ばずに日本語で打った文字は、取り消しのキーを1回押すと消える。もう1回押すと、その前に打った文字も消える。
#[test]
fn each_undo_takes_back_one_composed_text() {
    let shortcut_key = Modifiers::ctrl_or_meta();
    let mut runner = field_with("テキスト");
    compose(&mut runner, "に");
    compose(&mut runner, "");
    press(
        &mut runner,
        Key::Character("日本".to_owned()),
        Modifiers::empty(),
    );
    assert_eq!(shown_text(&runner), "テキスト日本");

    press(&mut runner, Key::Character("z".to_owned()), shortcut_key);
    assert_eq!(shown_text(&runner), "テキスト");
    press(&mut runner, Key::Character("z".to_owned()), shortcut_key);
    assert_eq!(shown_text(&runner), "");
}

// 選んだ範囲を日本語で置き換えた後、取り消しのキーを1回押すと、確定した文字が消える。もう1回押すと、選んでいた文字が戻る。
#[test]
fn two_undos_bring_back_a_range_replaced_by_a_composition() {
    let shortcut_key = Modifiers::ctrl_or_meta();
    let mut runner = field_with("テキスト");
    press(
        &mut runner,
        Key::Named(NamedKey::ArrowLeft),
        Modifiers::SHIFT,
    );
    compose(&mut runner, "に");
    compose(&mut runner, "");
    press(
        &mut runner,
        Key::Character("日本".to_owned()),
        Modifiers::empty(),
    );
    assert_eq!(shown_text(&runner), "テキス日本");

    press(&mut runner, Key::Character("z".to_owned()), shortcut_key);
    assert_eq!(shown_text(&runner), "テキス");
    press(&mut runner, Key::Character("z".to_owned()), shortcut_key);
    assert_eq!(shown_text(&runner), "テキスト");
}

// 範囲を選んだまま、変換中の文字のない日本語入力のイベントが届いても、選んだ範囲は消えない。
#[test]
fn empty_composition_keeps_a_selected_range() {
    let mut runner = field_with("テキスト");
    press(
        &mut runner,
        Key::Named(NamedKey::ArrowLeft),
        Modifiers::SHIFT,
    );

    compose(&mut runner, "");

    assert_eq!(shown_text(&runner), "テキスト");
}

// 入力欄の幅は、入力欄に決めた幅である。割合で決めた幅は、入力欄を置いた場所の幅に対する割合である。残りの幅を分け合う欄は、隣の部品を除いた幅になる。
#[test]
fn field_is_as_wide_as_its_input_asks() {
    for (width, expected) in [
        (Size::px(200.), 200.),
        (Size::percent(50.), 150.),
        (Size::fill(), 300.),
        (Size::flex(1.), 240.),
    ] {
        let (runner, ()) = TestingRunner::new(
            move || {
                let text = use_state(String::new);
                rect()
                    .horizontal()
                    .content(Content::Flex)
                    .width(Size::px(300.))
                    .child(TextField::new(Input::new(text).width(width.clone())))
                    .child(rect().width(Size::px(60.)))
            },
            WINDOW.into(),
            |_| {},
            1.,
        );
        let shown = runner
            .find(|node, element| {
                (element.accessibility().builder.role() == AccessibilityRole::TextInput)
                    .then(|| node.layout().area.width())
            })
            .expect("the field is shown");
        assert!((shown - expected).abs() < 0.01, "{shown} {expected}");
    }
}
