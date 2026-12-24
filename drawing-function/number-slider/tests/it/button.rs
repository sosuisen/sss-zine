use freya::prelude::*;
use freya_testing::prelude::*;
use number_slider::{NumberField, SliderRange};

const BUTTON: &str = "Number slider";
const OUTSIDE: (f64, f64) = (250., 150.);

fn field(is_enabled: bool) -> impl IntoElement {
    let text = use_state(|| "5".to_owned());
    let input_id = use_hook(AccessibilityId::new_unique);
    let range = SliderRange {
        min: 0.,
        max: 100.,
        step: 1.,
    };
    rect().expanded().child(
        NumberField::new(Input::new(text), input_id, range, EventHandler::new(|_| {}))
            .button_name(BUTTON)
            .enabled(is_enabled),
    )
}

fn shown(is_enabled: bool) -> (TestingRunner, (f64, f64)) {
    let (mut runner, ()) =
        TestingRunner::new(move || field(is_enabled), (300., 200.).into(), |_| (), 1.);
    runner.sync_and_update();
    let center = runner
        .find(|node, element| {
            (element.accessibility().builder.label() == Some(BUTTON))
                .then(|| node.layout().area.center())
        })
        .expect("missing the button");
    (runner, (f64::from(center.x), f64::from(center.y)))
}

fn color_of_the_mark(runner: &TestingRunner) -> Option<Fill> {
    runner
        .find(|_, element| {
            (element.accessibility().builder.label() == Some(BUTTON))
                .then(|| Rect::try_downcast(element))
                .flatten()
        })
        .expect("missing the button")
        .text_style_data
        .color
}

fn move_to(runner: &mut TestingRunner, at: (f64, f64)) {
    runner.move_cursor(at);
    runner.sync_and_update();
    runner.sync_and_update();
}

// ▼の上では、カーソルは指先の形で、▼の色が変わる。離れると、どちらも元に戻る。
#[test]
fn button_shows_the_hand_and_changes_its_color_under_the_pointer() {
    let (mut runner, button) = shown(true);
    let normal = color_of_the_mark(&runner);

    move_to(&mut runner, button);
    assert_eq!(runner.cursor_icon(), CursorIcon::Pointer);
    assert_ne!(color_of_the_mark(&runner), normal);

    move_to(&mut runner, OUTSIDE);
    assert_eq!(runner.cursor_icon(), CursorIcon::Default);
    assert_eq!(color_of_the_mark(&runner), normal);
}

// 押せない▼の上では、カーソルも▼の色も変わらない。
#[test]
fn disabled_button_keeps_the_cursor_and_its_color_under_the_pointer() {
    let (mut runner, button) = shown(false);
    let normal = color_of_the_mark(&runner);

    move_to(&mut runner, button);

    assert_eq!(runner.cursor_icon(), CursorIcon::Default);
    assert_eq!(color_of_the_mark(&runner), normal);
}
