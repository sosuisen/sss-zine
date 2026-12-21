use freya_testing::prelude::*;
use tempfile::TempDir;

use super::file_menu::menu_item;
use super::sheet_view::{label_area, show_sheet};
use super::text::click;

const WINDOW: (f32, f32) = (1024., 768.);
const FILE: &str = "ファイル";
const ABOUT: &str = "このアプリについて";
const QUIT: &str = "終了";
const ITEMS_ABOVE: [&str; 5] = [
    "新規...",
    "開く...",
    "保存",
    "別名で保存...",
    "アプリの設定...",
];

fn press_label(runner: &mut TestingRunner, text: &str) {
    let area = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"));
    click(runner, area.center());
}

// 「ファイル」のメニューでは、「このアプリについて」が、「終了」のすぐ上に並ぶ。
#[test]
fn file_menu_shows_the_about_item_just_above_quit() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));

    press_label(&mut runner, FILE);

    let about = menu_item(&runner, ABOUT).top;
    let quit = menu_item(&runner, QUIT).top;
    assert!(about < quit, "{about} {quit}");
    for item in ITEMS_ABOVE {
        let top = menu_item(&runner, item).top;
        assert!(top < about, "{item}: {top} {about}");
    }
}
