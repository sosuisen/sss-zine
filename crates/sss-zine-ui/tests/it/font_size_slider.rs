use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::font_size::font_size_fields;
use super::sheet_view::{Area, area_of, label_area, show_sheet};
use super::text::{add_sample_text, click};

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
