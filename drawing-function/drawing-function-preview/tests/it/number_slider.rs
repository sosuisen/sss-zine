use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;

use crate::screen::{Area, area_of, click, entry, named_area, painted_color, show};

const APP_BLUE: [u8; 3] = [0, 120, 255];

fn button(runner: &TestingRunner, label: &str) -> Area {
    named_area(
        runner,
        AccessibilityRole::Button,
        &format!("{label} slider"),
    )
    .expect("missing the button of the slider")
}

fn slider(runner: &TestingRunner, label: &str) -> Option<Area> {
    named_area(runner, AccessibilityRole::Slider, label)
}

fn open_the_slider(runner: &mut TestingRunner, label: &str) -> Area {
    let at = button(runner, label).center();
    click(runner, at);
    slider(runner, label).expect("the slider did not open")
}

// 整数のフィールドの▼を押すと、入力欄の下にスライダーが開く。右の端を押すと、入力欄は最大値になる。
#[test]
fn the_slider_of_an_integer_field_opens_under_the_entry_and_its_right_end_gives_the_maximum() {
    let mut runner = show();
    assert!(slider(&runner, "数").is_none());

    let strip = open_the_slider(&mut runner, "数");
    assert!(strip.top >= entry(&runner, "数").area.bottom());
    click(&mut runner, (strip.right() - 1., strip.center().1));

    assert_eq!(entry(&runner, "数").text, "20");
}

// 小数のフィールドのスライダーは、左の端で最小値に、右の端で最大値になる。
#[test]
fn the_slider_of_a_float_field_runs_from_its_minimum_to_its_maximum() {
    let mut runner = show();
    let strip = open_the_slider(&mut runner, "倍率");

    click(&mut runner, (strip.left + 1., strip.center().1));
    assert_eq!(entry(&runner, "倍率").text, "0");
    click(&mut runner, (strip.right() - 1., strip.center().1));
    assert_eq!(entry(&runner, "倍率").text, "4");
}

// スライダーの棒は、つまみの左が、アプリと同じ青で塗られ、つまみの右は、それと違う色である。
#[test]
fn the_bar_left_of_the_thumb_is_the_blue_of_the_app_and_the_rest_has_another_color() {
    let mut runner = show();
    let strip = open_the_slider(&mut runner, "倍率");
    let y = strip.center().1;

    let filled = painted_color(&mut runner, (strip.left + 14., y));
    let rest = painted_color(&mut runner, (strip.right() - 14., y));

    assert_eq!(filled, APP_BLUE);
    assert_ne!(rest, filled);
}

fn focused_area(runner: &mut TestingRunner) -> Option<Area> {
    let focus = runner.sync_and_update().focus;
    runner.find(|node, element| {
        (element.accessibility().a11y_id == Some(focus)).then(|| area_of(&node))
    })
}

// 数の入力欄でTabを1回押すと、フォーカスは次の倍率の入力欄に移る。▼のボタンには止まらない。
#[test]
fn one_tab_goes_from_a_number_field_to_the_next_field() {
    let mut runner = show();
    let at = entry(&runner, "数").area.center();
    click(&mut runner, at);
    assert_eq!(focused_area(&mut runner), Some(entry(&runner, "数").area));

    runner.press_key(Key::Named(NamedKey::Tab));
    runner.sync_and_update();

    assert_eq!(focused_area(&mut runner), Some(entry(&runner, "倍率").area));
}

// 倍率の入力欄でAlt+↓を押すと、スライダーが開き、フォーカスがスライダーに移る。
#[test]
fn alt_down_in_a_number_field_opens_its_slider_with_the_focus() {
    let mut runner = show();
    let at = entry(&runner, "倍率").area.center();
    click(&mut runner, at);

    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowDown),
        code: Code::ArrowDown,
        modifiers: Modifiers::ALT,
    });
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    let strip = slider(&runner, "倍率").expect("the slider did not open");
    assert_eq!(focused_area(&mut runner), Some(strip));
}
