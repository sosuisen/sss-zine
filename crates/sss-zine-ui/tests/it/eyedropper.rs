use accesskit::Toggled;
use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::color_panel::{button_area, panel_area};
use super::format_dialog::show_with_text;
use super::format_shadow::input;
use super::saving::{FakeDialog, show};
use super::sheet_view::{Area, area_of, drop_files, plain_png, sheet_area, wait_for_color};
use super::text::{add_sample_text, click};

const EYEDROPPER: &str = "スポイト";
const HEX: &str = "HEX";
const TEXT_COLOR: &str = "文字の色";
const TEXT_COLOR_CODE: &str = "文字の色のコード";
const RED: [u8; 3] = [255, 0, 0];

struct Toggle {
    area: Area,
    is_on: bool,
}

fn eyedropper(runner: &TestingRunner) -> Option<Toggle> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Button
            && accessibility.builder.label() == Some(EYEDROPPER))
        .then(|| Toggle {
            area: area_of(&node),
            is_on: accessibility.builder.toggled() == Some(Toggled::True),
        })
    })
}

fn shown_eyedropper(runner: &TestingRunner) -> Toggle {
    eyedropper(runner).expect("missing the eyedropper button")
}

fn press_eyedropper(runner: &mut TestingRunner) {
    let button = shown_eyedropper(runner).area;
    click(runner, button.center());
}

fn show_with_a_red_image_and_a_text(dir: &TempDir) -> (TestingRunner, (f32, f32)) {
    let mut runner = show(dir, &FakeDialog::default());
    let sheet = sheet_area(&runner);
    let at = (sheet.left + 60., sheet.bottom() - 60.);
    let file = plain_png(dir.path(), "sample.png", 80, RED);
    drop_files(&mut runner, &[file], at);
    wait_for_color(&mut runner, at, RED);
    add_sample_text(&mut runner);
    (runner, at)
}

fn open_panel(runner: &mut TestingRunner, swatch: &str) {
    let swatch = button_area(runner, swatch);
    click(runner, swatch.center());
}

// 色を選ぶパネルのHEXの欄の右に、スポイトのボタンがある。ボタンは、HEXの欄と同じ行にあり、欄より高くなく、パネルの中に収まる。
#[test]
fn eyedropper_button_is_at_the_right_of_the_hex_field_in_the_same_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    open_panel(&mut runner, TEXT_COLOR);

    let button = eyedropper(&runner)
        .expect("missing the eyedropper button")
        .area;
    let field = input(&runner, HEX).area;
    let panel = panel_area(&runner).expect("missing the panel");
    assert!(field.right() <= button.left, "{field:?} {button:?}");
    assert!(button.right() < panel.right(), "{button:?} {panel:?}");
    assert!((button.center().1 - field.center().1).abs() <= 1.);
    assert!(button.height <= field.height, "{button:?} {field:?}");
}

// 文字の色のパネルでスポイトのボタンを押すと、ボタンは押された状態になる。そのあと台紙の上の赤い画像を押すと、文字の色は赤になり、HEXの欄と色のコードの欄は#ff0000になる。パネルは開いたままで、ボタンは押された状態でなくなる。
#[test]
fn pressing_the_sheet_with_the_eyedropper_takes_the_color_painted_there() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    open_panel(&mut runner, TEXT_COLOR);
    assert!(!shown_eyedropper(&runner).is_on);

    press_eyedropper(&mut runner);
    assert!(shown_eyedropper(&runner).is_on);
    click(&mut runner, red);

    assert_eq!(input(&runner, HEX).text, "#ff0000");
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#ff0000");
    assert!(panel_area(&runner).is_some());
    assert!(!shown_eyedropper(&runner).is_on);
}
