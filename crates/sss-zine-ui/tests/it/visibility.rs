use freya_testing::prelude::*;

use tempfile::TempDir;

use super::object_opacity::{
    KINDS, LOWER, OVER_LOWER, file_with_look, opened, rendered, top_color,
};
use super::saving::FakeDialog;
use super::sheet_view::sheet_area;

fn color_over_lower(runner: &mut TestingRunner) -> Option<[u8; 3]> {
    let sheet = sheet_area(runner);
    let picture = rendered(runner);
    top_color(&picture, (sheet.left, sheet.top), 1., OVER_LOWER, LOWER)
}

// 非表示のオブジェクトは、台紙に描かれない。下の画像がそのまま見える。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn hidden_object_is_not_drawn_on_the_sheet() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let file = file_with_look(dir.path(), kind, r#""visible": false"#);
        let mut runner = opened(&dir, file, &FakeDialog::default());

        assert_eq!(color_over_lower(&mut runner), None, "{kind:?}");
    }
}
