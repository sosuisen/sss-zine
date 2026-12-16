use freya_testing::prelude::*;
use sss_zine_core::RgbColor;
use tempfile::TempDir;

use super::format_dialog::show_with_text;
use super::format_shadow::input;
use super::saving::FakeDialog;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, area_of};
use super::text::click;

const PANEL: &str = "色を選ぶパネル";
const SQUARE: &str = "彩度と明度";
const HEX: &str = "HEX";
const TEXT_COLOR: &str = "文字の色";
const TEXT_COLOR_CODE: &str = "文字の色のコード";

pub(super) fn button_area(runner: &TestingRunner, name: &str) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(name))
            .then(|| area_of(&node))
        })
        .unwrap_or_else(|| panic!("missing the button: {name}"))
}

pub(super) fn panel_area(runner: &TestingRunner) -> Option<Area> {
    group_area(runner, PANEL)
}

pub(super) fn square_at(runner: &TestingRunner, (x, y): (f32, f32)) -> (f32, f32) {
    let square = group_area(runner, SQUARE).expect("missing the square");
    (
        square.left + square.width * x,
        square.top + square.height * y,
    )
}

fn is_reddish(color: RgbColor) -> bool {
    color.red() > 200 && color.green() < 60 && color.blue() < 60
}

// 文字の色の見本のボタンを押すと、色を選ぶパネルが開き、パネルのHEXの欄は、文字の色のコードを示す。四角形の右上を押すと、文字の色は赤に近い色になり、パネルのHEXの欄と、パネルの外の色のコードの欄も、その色のコードになる。
#[test]
fn text_color_is_picked_in_the_color_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    assert!(panel_area(&runner).is_none());
    let swatch = button_area(&runner, TEXT_COLOR);

    click(&mut runner, swatch.center());

    assert!(panel_area(&runner).is_some());
    assert_eq!(input(&runner, HEX).text, "#000000");
    let at = square_at(&runner, (0.95, 0.05));
    click(&mut runner, at);
    let picked = RgbColor::parse(&input(&runner, HEX).text).unwrap();
    assert!(is_reddish(picked), "{picked:?}");
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, picked.to_hex());
}
