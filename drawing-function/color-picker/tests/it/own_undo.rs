use std::time::Duration;

use color_picker::{ColorHistory, ColorPanel, TextField, is_field_key};
use freya::prelude::*;
use freya_testing::prelude::*;

use crate::panel::{INSIDE_THE_SWATCH, WINDOW, texts};

const SHORTCUT_KEY: Modifiers = if cfg!(target_os = "macos") {
    Modifiers::META
} else {
    Modifiers::CONTROL
};
const UNDO: (&str, Modifiers) = ("z", SHORTCUT_KEY);
const REDO: (&str, Modifiers) = ("Z", SHORTCUT_KEY.union(Modifiers::SHIFT));
const REDO_BY_Y: (&str, Modifiers) = ("y", SHORTCUT_KEY);

fn shown(host: impl Fn() -> Rect + 'static) -> (TestingRunner, State<Vec<String>>) {
    TestingRunner::new(
        move || {
            let mut reached = use_consume::<State<Vec<String>>>();
            host()
                .expanded()
                .on_global_key_down(move |event: Event<KeyboardEventData>| {
                    if let Key::Character(letter) = &event.key {
                        reached.write().push(letter.clone());
                    }
                })
        },
        WINDOW.into(),
        |runner| runner.provide_root_context(|| State::create(Vec::new())),
        1.,
    )
}

fn settle(runner: &mut TestingRunner) {
    runner.poll(Duration::from_millis(5), Duration::from_millis(50));
}

fn press(runner: &mut TestingRunner, (letter, modifiers): (&str, Modifiers)) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(letter.to_owned()),
        code: Code::Unidentified,
        modifiers,
    });
    settle(runner);
}

fn fields(runner: &TestingRunner) -> Vec<(String, (f64, f64))> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::TextInput).then(|| {
            let center = node.layout().area.center();
            (
                accessibility.builder.label().unwrap_or_default().to_owned(),
                (f64::from(center.x), f64::from(center.y)),
            )
        })
    })
}

fn typed(runner: &mut TestingRunner, index: usize) -> (String, String) {
    let (before, at) = fields(runner)[index].clone();
    runner.click_cursor(at);
    settle(runner);
    runner.write_text("1");
    settle(runner);
    let after = fields(runner)[index].0.clone();
    assert_ne!(after, before);
    (before, after)
}

fn text_field(own_undo: Option<bool>) -> Rect {
    let text = use_state(|| "5".to_owned());
    let field = TextField::new(Input::new(text).on_pre_key_down(is_field_key));
    rect().child(match own_undo {
        Some(own_undo) => field.own_undo(own_undo),
        None => field,
    })
}

fn color_panel(own_undo: Option<bool>) -> Rect {
    ColorHistory::use_in_memory().provide();
    let panel = ColorPanel::new(Color::RED, texts(), |_: Color| {});
    rect().child(match own_undo {
        Some(own_undo) => panel.own_undo(own_undo),
        None => panel,
    })
}

fn check_own_undo(runner: &mut TestingRunner, index: usize) {
    let (before, after) = typed(runner, index);
    for (key, expected) in [
        (UNDO, &before),
        (REDO, &after),
        (("Z", SHORTCUT_KEY), &before),
        (REDO_BY_Y, &after),
    ] {
        press(runner, key);
        assert_eq!(&fields(runner)[index].0, expected, "{index} {key:?}");
    }
}

fn check_no_own_undo(runner: &mut TestingRunner, mut reached: State<Vec<String>>, index: usize) {
    let (_, after) = typed(runner, index);
    reached.write().clear();
    for key in [UNDO, REDO, REDO_BY_Y] {
        press(runner, key);
        assert_eq!(fields(runner)[index].0, after, "{index} {key:?}");
    }
    assert_eq!(*reached.peek(), ["z", "Z", "y"], "{index}");
}

// 何も選ばないか、欄の取り消しを有効にすると、取り消しとやり直しのキーは、欄の文字を戻し、また進める。ウィンドウには届かない。
#[test]
fn text_field_undoes_its_own_characters_unless_told_otherwise() {
    for own_undo in [None, Some(true)] {
        let (mut runner, reached) = shown(move || text_field(own_undo));
        check_own_undo(&mut runner, 0);
        assert!(reached.peek().is_empty());
    }
}

// 欄の取り消しを無効にすると、取り消しとやり直しのキーは、欄の文字を変えず、ウィンドウに届く。ほかの字は、今までどおり欄に入り、ウィンドウには届かない。
#[test]
fn text_field_without_its_own_undo_hands_the_undo_keys_to_the_window() {
    let (mut runner, reached) = shown(|| text_field(Some(false)));
    check_no_own_undo(&mut runner, reached, 0);

    press(&mut runner, ("a", SHORTCUT_KEY));
    press(&mut runner, ("z", Modifiers::empty()));

    assert_eq!(fields(&runner)[0].0, "z");
    assert_eq!(reached.peek().len(), 3);
}

fn opened(own_undo: Option<bool>) -> (TestingRunner, State<Vec<String>>) {
    let (mut runner, reached) = shown(move || color_panel(own_undo));
    settle(&mut runner);
    runner.click_cursor(INSIDE_THE_SWATCH);
    settle(&mut runner);
    assert_eq!(fields(&runner).len(), 7);
    (runner, reached)
}

// 色を選ぶパネルのどの欄も、何も選ばないか、欄の取り消しを有効にすると、自分の文字を戻し、また進める。
#[test]
fn every_field_of_the_color_panel_undoes_its_own_characters_unless_told_otherwise() {
    for own_undo in [None, Some(true)] {
        for index in 0..7 {
            let (mut runner, reached) = opened(own_undo);
            check_own_undo(&mut runner, index);
            assert!(reached.peek().is_empty());
        }
    }
}

// 色を選ぶパネルのどの欄も、欄の取り消しを無効にすると、文字を変えず、取り消しとやり直しのキーをウィンドウに渡す。
#[test]
fn every_field_of_the_color_panel_without_its_own_undo_hands_the_undo_keys_to_the_window() {
    for index in 0..7 {
        let (mut runner, reached) = opened(Some(false));
        check_no_own_undo(&mut runner, reached, index);
    }
}
