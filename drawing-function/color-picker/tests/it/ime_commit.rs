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
