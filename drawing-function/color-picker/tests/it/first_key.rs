use std::time::Duration;

use color_picker::{TextField, is_field_key};
use freya::prelude::*;
use freya_testing::prelude::*;

use crate::panel::WINDOW;

const TEXT: &str = "12345";

fn field() -> TestingRunner {
    let (runner, ()) = TestingRunner::new(
        || {
            let text = use_state(|| TEXT.to_owned());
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
    runner
}

fn settle(runner: &mut TestingRunner) {
    runner.poll(Duration::from_millis(5), Duration::from_millis(50));
}

fn ends(runner: &TestingRunner) -> ((f64, f64), (f64, f64)) {
    runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::TextInput).then(|| {
                let area = node.layout().area;
                let y = f64::from(area.center().y);
                (
                    (f64::from(area.min_x()) + 4., y),
                    (f64::from(area.max_x()) - 4., y),
                )
            })
        })
        .expect("the field is shown")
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

fn click_with_moves(runner: &mut TestingRunner, at: (f64, f64), released_at: (f64, f64)) {
    runner.move_cursor(at);
    settle(runner);
    runner.press_cursor(at);
    settle(runner);
    runner.move_cursor(released_at);
    settle(runner);
    runner.release_cursor(released_at);
    settle(runner);
}

fn pressed(runner: &mut TestingRunner, key: NamedKey) -> String {
    runner.press_key(Key::Named(key));
    settle(runner);
    shown_text(runner)
}

fn typed(runner: &mut TestingRunner, text: &str) -> String {
    runner.write_text(text);
    settle(runner);
    shown_text(runner)
}

// 入力欄の終わりをクリックし、押したまま同じ位置への移動が届いても、最初の←でキャレットが1文字戻る。
#[test]
fn the_first_left_arrow_after_a_click_with_a_move_to_the_same_point_moves_the_caret() {
    let mut runner = field();
    let (_, end) = ends(&runner);
    click_with_moves(&mut runner, end, end);
    pressed(&mut runner, NamedKey::ArrowLeft);
    assert_eq!(typed(&mut runner, "x"), "1234x5");
}

// 入力欄の終わりをクリックし、押したまま同じ位置への移動が届いても、最初のBackspaceで1文字消える。
#[test]
fn the_first_backspace_after_a_click_with_a_move_to_the_same_point_deletes_a_character() {
    let mut runner = field();
    let (_, end) = ends(&runner);
    click_with_moves(&mut runner, end, end);
    assert_eq!(pressed(&mut runner, NamedKey::Backspace), "1234");
}

// 入力欄の始めをクリックし、押したまま同じ位置への移動が届いても、最初のDeleteで1文字消える。
#[test]
fn the_first_delete_after_a_click_with_a_move_to_the_same_point_deletes_a_character() {
    let mut runner = field();
    let (start, _) = ends(&runner);
    click_with_moves(&mut runner, start, start);
    assert_eq!(pressed(&mut runner, NamedKey::Delete), "2345");
}

// 入力欄の始めから終わりまでドラッグすると、文字がすべて選ばれ、打った文字で置き換わる。
#[test]
fn a_drag_over_the_field_selects_its_text() {
    let mut runner = field();
    let (start, end) = ends(&runner);
    click_with_moves(&mut runner, start, end);
    assert_eq!(typed(&mut runner, "x"), "x");
}

// 入力欄の終わりをクリックし、押したまま2pxだけ動いても、最初のBackspaceで1文字消える。
#[test]
fn the_first_backspace_after_a_click_with_a_move_of_two_pixels_deletes_a_character() {
    let mut runner = field();
    let (_, (x, y)) = ends(&runner);
    click_with_moves(&mut runner, (x, y), (x - 2., y));
    assert_eq!(pressed(&mut runner, NamedKey::Backspace), "1234");
}
