use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use number_slider::{NumberField, SliderRange};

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
        (300., 200.).into(),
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

fn number_field(own_undo: Option<bool>) -> Rect {
    let text = use_state(|| "5".to_owned());
    let input_id = use_hook(AccessibilityId::new_unique);
    let range = SliderRange {
        min: 0.,
        max: 100.,
        step: 1.,
    };
    let field = NumberField::new(Input::new(text), input_id, range, EventHandler::new(|_| {}));
    rect().child(match own_undo {
        Some(own_undo) => field.own_undo(own_undo),
        None => field,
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
fn number_field_undoes_its_own_characters_unless_told_otherwise() {
    for own_undo in [None, Some(true)] {
        let (mut runner, reached) = shown(move || number_field(own_undo));
        check_own_undo(&mut runner, 0);
        assert!(reached.peek().is_empty());
    }
}

// 欄の取り消しを無効にすると、取り消しとやり直しのキーは、欄の文字を変えず、ウィンドウに届く。
#[test]
fn number_field_without_its_own_undo_hands_the_undo_keys_to_the_window() {
    let (mut runner, reached) = shown(|| number_field(Some(false)));
    check_no_own_undo(&mut runner, reached, 0);
}
