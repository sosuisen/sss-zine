use freya_testing::prelude::*;
use sss_zine_core::RgbColor;
use tempfile::TempDir;

use super::format_dialog::{drag, show_with_text};
use super::format_shadow::{input, type_into};
use super::saving::FakeDialog;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, area_of};
use super::text::click;

const PANEL: &str = "色を選ぶパネル";
const SQUARE: &str = "彩度と明度";
const HUE: &str = "色相";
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

// 文字の色のパネルのRの欄に255と打つと、文字の色は赤になる。パネルのHEXの欄は#ff0000に、HとSとVの欄は0、100、100になる。
#[test]
fn typed_red_makes_the_text_red_and_shows_its_hue_saturation_and_value() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_into(&mut runner, "R", "255");

    assert_eq!(input(&runner, HEX).text, "#ff0000");
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#ff0000");
    let shown = ["H", "S", "V"].map(|name| input(&runner, name).text);
    assert_eq!(shown, ["0", "100", "100"]);
}

// パネルのRの欄に範囲の外の256を打っても、Gの欄に数でない文字を打っても、文字の色は変わらない。
#[test]
fn out_of_range_or_not_a_number_leaves_the_text_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_into(&mut runner, "R", "256");
    type_into(&mut runner, "G", "x");

    assert_eq!(input(&runner, HEX).text, "#000000");
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
}

// パネルのGのスライダーの右の端の近くを押すと、文字の色は緑に近い色になり、Gの欄はその緑を示す。
#[test]
fn pressing_near_the_right_end_of_the_green_slider_makes_the_text_green() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let field = input(&runner, "G").area;

    click(&mut runner, (field.left - 12., field.center().1));

    let picked = RgbColor::parse(&input(&runner, TEXT_COLOR_CODE).text).unwrap();
    assert!(picked.green() > 230, "{picked:?}");
    assert_eq!((picked.red(), picked.blue()), (0, 0));
    assert_eq!(input(&runner, "G").text, picked.green().to_string());
}

// パネルのHEXの欄に色のコードを打つと、文字の色はその色になり、Rの欄はその赤を示す。
#[test]
fn typed_hex_in_the_panel_changes_the_text_color_and_the_channels() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_into(&mut runner, HEX, "#804020");

    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#804020");
    let shown = ["R", "G", "B"].map(|name| input(&runner, name).text);
    assert_eq!(shown, ["128", "64", "32"]);
}

// 彩度と明度の四角の左下を押したまま右上へ動かすと、文字の色は、動かした先の赤に近い色になる。
#[test]
fn dragging_in_the_square_makes_the_text_the_color_where_it_ends() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let from = square_at(&runner, (0.05, 0.95));
    let to = square_at(&runner, (0.95, 0.05));

    drag(&mut runner, from, (to.0 - from.0, to.1 - from.1), true);

    let picked = RgbColor::parse(&input(&runner, TEXT_COLOR_CODE).text).unwrap();
    assert!(is_reddish(picked), "{picked:?}");
}

// 赤を選んでから、色相の帯の3分の1の所を押すと、文字の色は緑に近い色になる。
#[test]
fn pressing_the_hue_bar_changes_the_hue_of_the_text_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let red = square_at(&runner, (0.95, 0.05));
    click(&mut runner, red);
    let hue = group_area(&runner, HUE).expect("missing the hue bar");

    click(&mut runner, (hue.left + hue.width / 3., hue.center().1));

    let picked = RgbColor::parse(&input(&runner, TEXT_COLOR_CODE).text).unwrap();
    assert!(
        picked.green() > 200 && picked.red() < 60 && picked.blue() < 60,
        "{picked:?}"
    );
}

// Rのスライダーの左の端を押したまま右の端の近くへ動かすと、文字の赤は、動かした先の値になる。
#[test]
fn dragging_the_red_slider_makes_the_text_red() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let field = input(&runner, "R").area;
    let from = (field.left - 100., field.center().1);

    drag(&mut runner, from, (100. - 12., 0.), true);

    let picked = RgbColor::parse(&input(&runner, TEXT_COLOR_CODE).text).unwrap();
    assert!(picked.red() > 230, "{picked:?}");
    assert_eq!((picked.green(), picked.blue()), (0, 0));
}

// 黒から、Vの欄に100と打つと白に、続けてSの欄に100と打つと赤に、Hの欄に240と打つと青になる。
#[test]
fn typed_hue_saturation_and_value_make_the_text_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_into(&mut runner, "V", "100");
    let white = input(&runner, TEXT_COLOR_CODE).text;
    type_into(&mut runner, "S", "100");
    let red = input(&runner, TEXT_COLOR_CODE).text;
    type_into(&mut runner, "H", "240");
    let blue = input(&runner, TEXT_COLOR_CODE).text;

    assert_eq!([white, red, blue], ["#ffffff", "#ff0000", "#0000ff"]);
}
