use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::format_dialog::show_with_text;
use super::format_spacing::input;
use super::saving::FakeDialog;
use super::sheet_view::{Area, area_of};
use super::text::click;

const LETTER_SPACING: &str = "文字の間隔";
const LINE_HEIGHT: &str = "行の高さ";

fn node_area(runner: &TestingRunner, role: AccessibilityRole, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == role && accessibility.builder.label() == Some(name))
            .then(|| area_of(&node))
    })
}

pub(super) fn open_slider(runner: &mut TestingRunner, name: &str) {
    let button = node_area(
        runner,
        AccessibilityRole::Button,
        &format!("{name}のスライダー"),
    )
    .unwrap_or_else(|| panic!("missing the slider button of {name}"));
    click(runner, button.center());
}

pub(super) fn slider_values(runner: &TestingRunner, name: &str) -> Option<(f64, f64, f64)> {
    runner.find(|_, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Slider && builder.label() == Some(name)).then(
            || {
                Some((
                    builder.numeric_value()?,
                    builder.min_numeric_value()?,
                    builder.max_numeric_value()?,
                ))
            },
        )?
    })
}

pub(super) fn press_slider_end(runner: &mut TestingRunner, name: &str, at_right: bool) {
    let strip = node_area(runner, AccessibilityRole::Slider, name)
        .unwrap_or_else(|| panic!("missing the slider of {name}"));
    let x = if at_right {
        strip.right() - 1.
    } else {
        strip.left + 1.
    };
    click(runner, (x, strip.center().1));
}

// 文字の間隔の欄の▼で開くスライダーは、-50%から200%までで、つまみは今の値にある。スライダーの右の端を押すと、文字の間隔は200%になる。
#[test]
fn letter_spacing_slider_runs_from_minus_50_to_200() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    open_slider(&mut runner, LETTER_SPACING);
    assert_eq!(
        slider_values(&runner, LETTER_SPACING),
        Some((0., -50., 200.))
    );
    press_slider_end(&mut runner, LETTER_SPACING, true);

    assert_eq!(input(&runner, LETTER_SPACING).text, "200");
}

// 行の高さが「自動」のとき、行の高さの欄の▼で開くスライダーは、50%から300%までで、つまみは100%の所にある。スライダーの右の端を押すと、行の高さは300%になる。
#[test]
fn line_height_slider_runs_from_50_to_300_and_shows_auto_at_100() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    assert_eq!(input(&runner, LINE_HEIGHT).text, "自動");

    open_slider(&mut runner, LINE_HEIGHT);
    assert_eq!(slider_values(&runner, LINE_HEIGHT), Some((100., 50., 300.)));
    press_slider_end(&mut runner, LINE_HEIGHT, true);

    assert_eq!(input(&runner, LINE_HEIGHT).text, "300");
}
