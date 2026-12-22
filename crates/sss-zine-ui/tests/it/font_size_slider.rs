use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::font_size::font_size_fields;
use super::sheet_view::{Area, area_of, show_sheet};
use super::text::add_sample_text;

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
    node_area(runner, AccessibilityRole::ComboBox, SLIDER_BUTTON)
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
