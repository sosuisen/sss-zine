use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::color_panel::{button_area, panel_area};
use super::format_dialog::show_with_text;
use super::format_shadow::input;
use super::saving::FakeDialog;
use super::sheet_view::{Area, area_of};
use super::text::click;

const EYEDROPPER: &str = "スポイト";
const HEX: &str = "HEX";
const TEXT_COLOR: &str = "文字の色";

struct Toggle {
    area: Area,
}

fn eyedropper(runner: &TestingRunner) -> Option<Toggle> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Button
            && accessibility.builder.label() == Some(EYEDROPPER))
        .then(|| Toggle {
            area: area_of(&node),
        })
    })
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
