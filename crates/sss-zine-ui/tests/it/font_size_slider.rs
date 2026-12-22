use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::font_size::{field_text, font_size_fields, replace_field_text, shown_font_sizes};
use super::sheet_view::{Area, area_of, label_area, show_sheet};
use super::text::{add_sample_text, click};
use super::waiting::settle;

const FONT_SIZE: &str = "フォントサイズ";
const SLIDER_BUTTON: &str = "フォントサイズのスライダー";

fn sample_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    runner
}

fn node_area(runner: &TestingRunner, role: AccessibilityRole, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == role && accessibility.builder.label() == Some(name))
            .then(|| area_of(&node))
    })
}

fn slider_button(runner: &TestingRunner) -> Area {
    node_area(runner, AccessibilityRole::Button, SLIDER_BUTTON)
        .expect("missing the button of the font size slider")
}

// フォントサイズの入力欄のすぐ右に、▼のボタンがある。ボタンの名前は「フォントサイズのスライダー」で、入力欄と同じ行にある。
#[test]
fn font_size_field_has_a_slider_button_at_its_right() {
    let dir = TempDir::new().unwrap();
    let runner = sample_text(&dir);

    let field = font_size_fields(&runner)[0].area;
    let button = slider_button(&runner);

    assert!(
        (field.right()..=field.right() + 4.).contains(&button.left),
        "{field:?} {button:?}"
    );
    assert!(
        button.top < field.center().1 && field.center().1 < button.bottom(),
        "{field:?} {button:?}"
    );
}

fn slider(runner: &TestingRunner) -> Option<Area> {
    node_area(runner, AccessibilityRole::Slider, FONT_SIZE)
}

fn press_slider_button(runner: &mut TestingRunner) {
    let button = slider_button(runner);
    click(runner, button.center());
}

// ▼を押すと、入力欄のすぐ下に、フォントサイズのスライダーが開く。スライダーの左の端は入力欄の左の端にそろい、幅は160px以上ある。スライダーは下の部品を押し下げないので、「px」の文字の位置は変わらない。もう一度▼を押すと、スライダーは閉じる。
#[test]
fn slider_button_opens_the_slider_under_the_field_and_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    let field = font_size_fields(&runner)[0].area;
    let unit = label_area(&runner, |text| text == "px");
    assert!(slider(&runner).is_none());

    press_slider_button(&mut runner);
    let opened = slider(&runner).expect("missing the font size slider");
    assert!(
        (field.bottom()..=field.bottom() + 8.).contains(&opened.top),
        "{field:?} {opened:?}"
    );
    assert!(
        (opened.left - field.left).abs() <= 1.,
        "{field:?} {opened:?}"
    );
    assert!(opened.width >= 160., "{opened:?}");
    assert_eq!(label_area(&runner, |text| text == "px"), unit);

    press_slider_button(&mut runner);
    assert!(slider(&runner).is_none());
}

fn slider_values(runner: &TestingRunner) -> Option<(f64, f64, f64)> {
    runner.find(|_, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Slider && builder.label() == Some(FONT_SIZE))
            .then(|| {
                Some((
                    builder.numeric_value()?,
                    builder.min_numeric_value()?,
                    builder.max_numeric_value()?,
                ))
            })
            .flatten()
    })
}

// スライダーの左の端は1px、右の端は100pxで、つまみは、入力欄のフォントサイズの所にある。
#[test]
fn open_slider_puts_its_handle_at_the_font_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "50");

    press_slider_button(&mut runner);

    assert_eq!(slider_values(&runner), Some((50., 1., 100.)));
}

// 入力欄に100pxより大きい値を打つと、フォントサイズはその値になり、スライダーのつまみは右の端に来る。入力欄の値は変わらない。
#[test]
fn slider_handle_stays_at_the_right_end_for_a_size_over_100() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "200");

    press_slider_button(&mut runner);

    assert_eq!(slider_values(&runner), Some((100., 1., 100.)));
    assert_eq!(field_text(&runner), "200");
}

fn mouse(runner: &mut TestingRunner, name: MouseEventName, at: (f32, f32)) {
    let button = (name != MouseEventName::MouseMove).then_some(MouseButton::Left);
    runner.send_event(PlatformEvent::Mouse {
        name,
        cursor: (f64::from(at.0), f64::from(at.1)).into(),
        button,
    });
    settle(runner);
}

// スライダーの上でボタンを押すと、その位置の値が、すぐにフォントサイズになり、入力欄にも出る。押したまま右の端より右へ動かすと100px、左の端より左へ動かすと1pxになる。ボタンを離しても、スライダーは開いたままである。
#[test]
fn dragging_the_slider_changes_the_font_size_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    press_slider_button(&mut runner);
    let strip = slider(&runner).expect("missing the font size slider");
    let middle = strip.center();

    mouse(&mut runner, MouseEventName::MouseMove, middle);
    mouse(&mut runner, MouseEventName::MouseDown, middle);
    let pressed = field_text(&runner).parse::<i64>().unwrap();
    assert!((45..=56).contains(&pressed), "{pressed}");
    assert_eq!(shown_font_sizes(&runner), [pressed as f32]);

    mouse(
        &mut runner,
        MouseEventName::MouseMove,
        (strip.right() + 40., middle.1),
    );
    assert_eq!(field_text(&runner), "100");
    assert_eq!(shown_font_sizes(&runner), [100.]);

    mouse(
        &mut runner,
        MouseEventName::MouseMove,
        (strip.left - 40., middle.1 + 30.),
    );
    assert_eq!(field_text(&runner), "1");

    mouse(
        &mut runner,
        MouseEventName::MouseUp,
        (strip.left - 40., middle.1 + 30.),
    );
    assert!(slider(&runner).is_some());
}
