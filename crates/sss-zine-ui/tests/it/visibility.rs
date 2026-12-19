use freya_testing::prelude::*;
use image::DynamicImage;

use tempfile::TempDir;

use super::exporting::export;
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

// 書き出したPNGにも、非表示のオブジェクトは描かれない。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn hidden_object_is_not_drawn_in_the_exported_png() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let dialog = FakeDialog::default();
        dialog.export(Some(dir.path().join("sample.png")));
        let file = file_with_look(dir.path(), kind, r#""visible": false"#);
        let mut runner = opened(&dir, file, &dialog);

        let picture = DynamicImage::ImageRgba8(export(&mut runner, &dir)).to_rgb8();

        assert_eq!(
            top_color(&picture, (0., 0.), 1., OVER_LOWER, LOWER),
            None,
            "{kind:?}"
        );
    }
}
