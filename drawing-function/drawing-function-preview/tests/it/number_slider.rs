use freya::prelude::*;
use freya_testing::prelude::*;

use crate::screen::{Area, click, entry, named_area, show};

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
