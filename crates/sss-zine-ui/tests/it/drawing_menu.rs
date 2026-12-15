use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{label_area, show_sheet};
use super::text::labelled_areas;

const ADD_SHAPE: &str = "図形を追加";
const ADD_TEXT: &str = "テキストを追加";
const PANEL: &str = "オブジェクトパネル";

fn add_shape_button(runner: &TestingRunner) -> super::sheet_view::Area {
    label_area(runner, |text| text == ADD_SHAPE).expect("missing the add shape button")
}

// オブジェクトパネルの上端に、「テキストを追加」と並んで、「図形を追加」のボタンがある。
#[test]
fn add_shape_button_is_at_the_top_of_the_object_panel() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    let panel = labelled_areas(&runner, PANEL)[0];
    let button = add_shape_button(&runner);
    let add_text = label_area(&runner, |text| text == ADD_TEXT).unwrap();

    assert!(button.left >= panel.left && button.right() <= panel.right());
    assert!((button.top - add_text.top).abs() < 1.);
}
