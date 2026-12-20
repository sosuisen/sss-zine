use freya_testing::prelude::*;
use tempfile::TempDir;

use super::language::{in_each_language, tr};
use super::sheet_view::{Area, label_area, show_sheet, toolbar_area};

const WINDOW: (f32, f32) = (1024., 768.);

fn named(runner: &TestingRunner, japanese: &'static str, english: &'static str) -> Area {
    let name = tr(japanese, english);
    label_area(runner, |text| text == name).unwrap_or_else(|| panic!("missing {name}"))
}

// ツールバーの「テキストを追加」の右に「縦書きテキストを追加」のボタンがあり、その右に「図形を追加」がある。日本語でも英語でも、ツールバーの右端の「上下反転」までが、ツールバーの中に収まる。
#[test]
fn add_vertical_text_button_sits_right_of_the_add_text_button_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let runner = show_sheet(dir.path(), WINDOW, (600, 400));

        let toolbar = toolbar_area(&runner);
        let horizontal = named(&runner, "テキストを追加", "Add text");
        let vertical = named(&runner, "縦書きテキストを追加", "Add vertical text");
        let shape = named(&runner, "図形を追加", "Add a shape");
        let last = named(&runner, "上下反転", "Flip vertically");

        assert!(
            horizontal.right() < vertical.left,
            "{horizontal:?} {vertical:?}"
        );
        assert!(vertical.right() < shape.left, "{vertical:?} {shape:?}");
        assert!((vertical.center().1 - horizontal.center().1).abs() < 1.);
        assert!(toolbar.top <= vertical.top && vertical.bottom() <= toolbar.bottom());
        assert!(last.right() <= toolbar.right(), "{last:?} {toolbar:?}");
    });
}
