use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{
    Area, area_of, assert_near, cancelled_dialogs, label_area, start_new_sheet,
};

fn input_areas(runner: &TestingRunner) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::TextInput)
            .then(|| area_of(&node))
    })
}

// 新規作成のダイアログの横、縦、色のコードの入力欄は、どれも、1行の文字の高さより8px高い。文字の上と下の余白は、4pxずつである。
#[test]
fn every_field_of_the_new_sheet_dialog_is_eight_px_higher_than_a_line_of_text() {
    let dir = TempDir::new().unwrap();
    let runner = start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs());

    let line = label_area(&runner, |label| label == "px").unwrap().height;
    let fields = input_areas(&runner);

    assert_eq!(fields.len(), 3, "{fields:?}");
    for field in fields {
        assert_near(field.height, line + 8.);
    }
}
