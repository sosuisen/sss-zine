use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{Area, area_of, drop_files, label_area, plain_png, show_sheet};
use super::text::add_sample_text;

const DEFAULT_FONT: &str = "既定のフォント";
const RED: [u8; 3] = [255, 0, 0];

struct Menu {
    shown: String,
    area: Area,
}

fn menus(runner: &TestingRunner) -> Vec<Menu> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ComboBox).then(|| Menu {
            shown: accessibility.builder.label().unwrap_or_default().to_owned(),
            area: area_of(&node),
        })
    })
}

fn menu(runner: &TestingRunner) -> Menu {
    let mut menus = menus(runner).into_iter();
    let menu = menus.next().expect("missing the font menu");
    assert!(menus.next().is_none(), "more than one font menu");
    menu
}

// フォントのメニューは、テキストオブジェクトを選択している間だけ、ツールバーのフォントサイズの入力欄の右に出る。新しいテキストオブジェクトでは、「既定のフォント」と出る。
#[test]
fn font_menu_shows_the_font_of_the_selected_text_object_only() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    assert!(menus(&runner).is_empty());

    add_sample_text(&mut runner);
    let menu = menu(&runner);
    assert_eq!(menu.shown, DEFAULT_FONT);
    let unit = label_area(&runner, |text| text == "px").expect("missing the font size field");
    assert!(unit.right() <= menu.area.left, "{unit:?} {:?}", menu.area);

    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    assert!(menus(&runner).is_empty());
}
