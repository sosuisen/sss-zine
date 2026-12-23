use freya::prelude::Platform;
use freya_testing::prelude::*;
use sss_zine_document::RgbColor;
use tempfile::TempDir;

use super::format_dialog::{drag, show_with_text};
use super::format_shadow::{input, type_into};
use super::format_spacing::dialog_area;
use super::saving::FakeDialog;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, area_of, label_area};
use super::text::click;
use super::waiting::settle;

const PANEL: &str = "色を選ぶパネル";
const SQUARE: &str = "彩度と明度";
const HUE: &str = "色相";
const HEX: &str = "HEX";
pub(super) const TEXT_COLOR: &str = "文字の色";
pub(super) const TEXT_COLOR_CODE: &str = "文字の色のコード";
const KNOB_REACH: i64 = 7;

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

pub(super) fn slider(runner: &TestingRunner, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Slider
            && accessibility.builder.label() == Some(name))
        .then(|| area_of(&node))
    })
}

fn slider_area(runner: &TestingRunner, name: &str) -> Area {
    slider(runner, name).unwrap_or_else(|| panic!("missing the slider: {name}"))
}

fn brightness_around(runner: &mut TestingRunner, (x, y): (f32, f32)) -> Vec<u32> {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let (x, y) = (x as i64, y as i64);
    (-KNOB_REACH..=KNOB_REACH)
        .flat_map(|dy| (-KNOB_REACH..=0).map(move |dx| (x + dx, y + dy)))
        .map(|(x, y)| {
            let [red, green, blue] = picture.get_pixel(x as u32, y as u32).0;
            (u32::from(red) + u32::from(green) + u32::from(blue)) / 3
        })
        .collect()
}

pub(super) fn type_in_panel(runner: &mut TestingRunner, name: &str, text: &str) {
    type_into(runner, name, text);
    settle(runner);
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

    type_in_panel(&mut runner, "R", "255");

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

    type_in_panel(&mut runner, "R", "256");
    type_in_panel(&mut runner, "G", "x");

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

    type_in_panel(&mut runner, HEX, "804020");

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

// Rのスライダーの中ほどを押したまま右の端の近くへ動かすと、文字の色は、赤のほぼいっぱいの色になる。
#[test]
fn dragging_the_red_slider_to_the_right_makes_the_text_almost_full_red() {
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

    type_in_panel(&mut runner, "V", "100");
    let white = input(&runner, TEXT_COLOR_CODE).text;
    type_in_panel(&mut runner, "S", "100");
    let red = input(&runner, TEXT_COLOR_CODE).text;
    type_in_panel(&mut runner, "H", "240");
    let blue = input(&runner, TEXT_COLOR_CODE).text;

    assert_eq!([white, red, blue], ["#ffffff", "#ff0000", "#0000ff"]);
}

// パネルのHEXの欄に正しくないコードを打ってから、Gの欄を押すと、HEXの欄は、今の色のコードに戻る。
#[test]
fn hex_field_shows_the_color_again_after_wrong_text_loses_the_focus() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    type_in_panel(&mut runner, HEX, "12");
    assert_eq!(input(&runner, HEX).text, "12");

    let other = input(&runner, "G").area;
    click(&mut runner, other.center());

    assert_eq!(input(&runner, HEX).text, "#000000");
}

// 赤のあとでHの欄に360と打ち、Gの欄を押しても、Hの欄は360のままで、文字の色は赤のままである。
#[test]
fn hue_of_360_stays_360() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    type_in_panel(&mut runner, "V", "100");
    type_in_panel(&mut runner, "S", "100");

    type_in_panel(&mut runner, "H", "360");
    let other = input(&runner, "G").area;
    click(&mut runner, other.center());

    assert_eq!(input(&runner, "H").text, "360");
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#ff0000");
}

// 書式のダイアログを下へ動かしてからパネルを開くと、パネルの下の端は600pxより下にある。パネルを開いたまま、ウィンドウを最小の大きさに縮めると、パネルはウィンドウの中に戻る。
#[test]
fn shrinking_the_window_brings_the_open_panel_back_inside() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let dialog = dialog_area(&runner);
    drag(
        &mut runner,
        (dialog.left + 40., dialog.top + 16.),
        (0., 160.),
        true,
    );
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let before = panel_area(&runner).unwrap();
    assert!(before.bottom() > 600., "{before:?}");

    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        (size.width, size.height) = sss_zine_ui::MIN_WINDOW_SIZE;
        root_size.set(size);
    });
    runner.sync_and_update();

    let after = panel_area(&runner).unwrap();
    let (width, height) = sss_zine_ui::MIN_WINDOW_SIZE;
    assert!(
        after.right() <= width && after.bottom() <= height,
        "{after:?}"
    );
    assert!(after.left >= 0. && after.top >= 0., "{after:?}");
}

// 四角を押したまま、パネルの外を押して閉じ、また開いても、ボタンを押さずに動かすだけでは、文字の色は変わらない。
#[test]
fn drag_does_not_outlive_the_closed_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let from = square_at(&runner, (0.05, 0.95));
    drag(&mut runner, from, (0., 0.), false);
    let outside = (5.0_f64, 5.0_f64);
    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: outside.into(),
        button: Some(MouseButton::Right),
    });
    runner.sync_and_update();
    assert!(panel_area(&runner).is_none());
    click(&mut runner, swatch.center());
    let before = input(&runner, TEXT_COLOR_CODE).text;

    let to = square_at(&runner, (0.95, 0.05));
    runner.move_cursor((f64::from(to.0), f64::from(to.1)));
    runner.sync_and_update();

    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, before);
}

// 四角形の上の辺の真ん中を押すと、文字の色は、彩度が半分の明るい赤になり、パネルは開いたままである。
#[test]
fn pressing_the_middle_of_the_top_of_the_square_makes_half_saturated_red_and_keeps_the_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    let at = square_at(&runner, (0.5, 0.0));
    click(&mut runner, at);

    assert!(panel_area(&runner).is_some());
    let picked = RgbColor::parse(&input(&runner, TEXT_COLOR_CODE).text).unwrap();
    assert_eq!(picked.red(), 255, "{picked:?}");
    assert!((118..=138).contains(&picked.green()), "{picked:?}");
    assert_eq!(picked.green(), picked.blue(), "{picked:?}");
}

// 黒から、Vの欄に50と打つと、文字の色は、明るさが半分の灰色になる。
#[test]
fn typed_value_of_50_makes_the_text_half_bright_gray() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_in_panel(&mut runner, "V", "50");

    let picked = RgbColor::parse(&input(&runner, TEXT_COLOR_CODE).text).unwrap();
    assert!((126..=129).contains(&picked.red()), "{picked:?}");
    assert_eq!(
        (picked.green(), picked.blue()),
        (picked.red(), picked.red())
    );
}

// Gのスライダーの真ん中を押すと、文字の緑は、半分の明るさの値になり、Gの欄もその値を示す。
#[test]
fn pressing_the_middle_of_the_green_slider_makes_half_green() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let slider = slider_area(&runner, "Gのスライダー");

    click(&mut runner, slider.center());

    let picked = RgbColor::parse(&input(&runner, TEXT_COLOR_CODE).text).unwrap();
    assert!((120..=135).contains(&picked.green()), "{picked:?}");
    assert_eq!((picked.red(), picked.blue()), (0, 0));
    assert_eq!(input(&runner, "G").text, picked.green().to_string());
}

// パネルの中の、押しても色の変わらない所（Rの文字）を押しても、パネルは開いたままである。
#[test]
fn pressing_a_quiet_part_of_the_panel_keeps_it_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let name = label_area(&runner, |text| text == "R").expect("missing the name");

    click(&mut runner, name.center());

    assert!(panel_area(&runner).is_some());
}

// 白のとき、R、G、Bのスライダーのつまみは右の端にあり、白い帯と白いパネルの上でも、暗い輪で見える。
#[test]
fn knobs_of_the_rgb_sliders_are_seen_on_white() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_in_panel(&mut runner, HEX, "ffffff");

    for name in ["Rのスライダー", "Gのスライダー", "Bのスライダー"] {
        let slider = slider_area(&runner, name);
        let around = brightness_around(&mut runner, (slider.right(), slider.center().1));
        let darkest = around.into_iter().min().unwrap();
        assert!(darkest < 160, "{name}: {darkest}");
    }
}

// 黒のとき、R、G、Bのスライダーのつまみは左の端にあり、黒い帯の上でも、明るい輪で見える。
#[test]
fn knobs_of_the_rgb_sliders_are_seen_on_black() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_in_panel(&mut runner, HEX, "000000");

    for name in ["Rのスライダー", "Gのスライダー", "Bのスライダー"] {
        let slider = slider_area(&runner, name);
        let inside = (slider.left + 5., slider.center().1);
        let color = super::sheet_view::painted_color(&mut runner, inside);
        assert!(color.iter().all(|part| *part > 200), "{name}: {color:?}");
    }
}

// H、S、Vの数の欄は、色相の帯のすぐ下に、左からこの順に、1行に並ぶ。R、G、Bの行は、その下にある。
#[test]
fn hue_saturation_and_value_fields_are_in_one_row_under_the_hue_bar() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);

    click(&mut runner, swatch.center());

    let hue = group_area(&runner, HUE).expect("missing the hue bar");
    let [h, s, v] = ["H", "S", "V"].map(|name| input(&runner, name).area);
    let red = input(&runner, "R").area;
    assert!(
        (0. ..16.).contains(&(h.top - hue.bottom())),
        "{h:?} {hue:?}"
    );
    assert!((h.top - s.top).abs() < 1. && (s.top - v.top).abs() < 1.);
    assert!(
        h.right() <= s.left && s.right() <= v.left,
        "{h:?} {s:?} {v:?}"
    );
    assert!(red.top >= h.bottom(), "{red:?} {h:?}");
}

// R、G、Bにはスライダーがあり、H、S、Vにはスライダーがない。
#[test]
fn only_red_green_and_blue_have_sliders() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);

    click(&mut runner, swatch.center());

    let with_slider: Vec<&str> = ["R", "G", "B", "H", "S", "V"]
        .into_iter()
        .filter(|name| slider(&runner, &format!("{name}のスライダー")).is_some())
        .collect();
    assert_eq!(with_slider, ["R", "G", "B"]);
}

// 四角の中を押すと、つまみの白い輪は、押した所のまわりに描かれる。
#[test]
fn knob_of_the_square_is_drawn_where_the_color_is_picked() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());
    let at = square_at(&runner, (0.75, 0.25));

    click(&mut runner, at);

    let ring = super::sheet_view::painted_color(&mut runner, (at.0 + 5., at.1));
    assert!(ring.iter().all(|part| *part > 200), "{ring:?}");
    let away = super::sheet_view::painted_color(&mut runner, (at.0 + 20., at.1));
    assert!(away[1] < 120 && away[2] < 120, "{away:?}");
}

// Rのスライダーの帯は、左の端が赤のない今の色、右の端が赤のいっぱいの今の色である。
#[test]
fn bar_of_the_red_slider_runs_from_no_red_to_full_red_of_the_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = button_area(&runner, TEXT_COLOR);
    click(&mut runner, swatch.center());

    type_in_panel(&mut runner, HEX, "804020");

    let slider = slider_area(&runner, "Rのスライダー");
    let y = slider.center().1;
    let left = super::sheet_view::painted_color(&mut runner, (slider.left + 3., y));
    let right = super::sheet_view::painted_color(&mut runner, (slider.right() - 3., y));
    assert!(left[0] < 30 && right[0] > 225, "{left:?} {right:?}");
    for end in [left, right] {
        assert!(
            end[1].abs_diff(64) < 12 && end[2].abs_diff(32) < 12,
            "{end:?}"
        );
    }
}
