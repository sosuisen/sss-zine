use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, put, role_areas};
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, show_sheet, start_new_sheet,
};
use super::text::click;

const FILE: &str = "ファイル";
const A4: &str = "A4(144dpi) - 1192x1684";

fn corners_inside(area: &Area) -> [(f32, f32); 4] {
    let (left, top) = (area.left + 1.5, area.top + 1.5);
    let (right, bottom) = (area.right() - 2.5, area.bottom() - 2.5);
    [(left, top), (right, top), (left, bottom), (right, bottom)]
}

fn assert_corners_have(runner: &mut TestingRunner, area: &Area, color: [u8; 3]) {
    for corner in corners_inside(area) {
        assert_eq!(
            painted_color(runner, corner),
            color,
            "{corner:?} of {area:?}"
        );
    }
}

fn assert_square_menus(runner: &mut TestingRunner, count: usize) {
    let menus = role_areas(runner, AccessibilityRole::Menu);
    assert_eq!(menus.len(), count, "{menus:?}");
    for menu in menus {
        let background = painted_color(runner, (menu.center().0, menu.top + 1.5));
        assert_corners_have(runner, &menu, background);
    }
}

fn row_with(runner: &TestingRunner, text: &str) -> Area {
    let names: Vec<Area> = runner.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|label| label.text == text)
            .map(|_| area_of(&node))
    });
    role_areas(runner, AccessibilityRole::MenuItem)
        .into_iter()
        .filter(|row| names.iter().any(|name| row.contains(name.center())))
        .max_by(|a, b| a.left.total_cmp(&b.left))
        .unwrap_or_else(|| panic!("missing the row of {text}"))
}

fn assert_colored_to_its_corners(runner: &mut TestingRunner, row: &Area, menu_background: [u8; 3]) {
    let color = painted_color(runner, (row.left + 1.5, row.center().1));
    assert_ne!(color, menu_background, "the row has no color of its own");
    assert_corners_have(runner, row, color);
}

fn show_add_shape_menu(dir: &TempDir) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), "shapes/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    runner
}

fn hover(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.move_cursor((f64::from(at.0), f64::from(at.1)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

// 「図形を追加」のメニューの外枠は、角が丸くない。四隅の内側も、メニューの背景の色である。
#[test]
fn add_shape_menu_has_square_corners() {
    let dir = TempDir::new().unwrap();

    let mut runner = show_add_shape_menu(&dir);

    assert_square_menus(&mut runner, 1);
}

// メニューの項目に乗ったときの色は、角が丸くなく、行の左端と右端の隅まで付く。
#[test]
fn hovered_item_is_colored_to_the_corners_of_its_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_add_shape_menu(&dir);
    let row = row_with(&runner, PROBE_NAME);
    let menu = role_areas(&runner, AccessibilityRole::Menu)[0];
    let menu_background = painted_color(&mut runner, (menu.center().0, menu.top + 1.5));

    hover(&mut runner, row.center());

    assert_colored_to_its_corners(&mut runner, &row, menu_background);
}

// 「ファイル」のメニューの外枠は、角が丸くない。四隅の内側も、メニューの背景の色である。
#[test]
fn file_menu_has_square_corners() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = label_area(&runner, |label| label == FILE).expect("missing the file menu");

    click(&mut runner, file.center());

    assert_square_menus(&mut runner, 1);
}

// 台紙サイズの規定値のプルダウンで、選ばれている項目の色は、角が丸くなく、行の左端と右端の隅まで付く。一覧の外枠の丸い角には、はみ出さない。
#[test]
fn selected_preset_is_colored_to_the_corners_of_its_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs());
    let shown = label_area(&runner, |label| label == A4).expect("missing the preset menu");
    click(&mut runner, shown.center());
    hover(&mut runner, (1., 1.));
    let rows: Vec<Area> = runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::MenuItem)
            .then(|| area_of(&node))
    });
    let row = rows
        .iter()
        .copied()
        .max_by(|a, b| a.top.total_cmp(&b.top))
        .expect("the menu is not open");
    let list_background = painted_color(&mut runner, (row.center().0, row.bottom() + 2.));
    let selected = row_with(&runner, A4);

    assert_colored_to_its_corners(&mut runner, &selected, list_background);
    for outside in [
        (selected.left - 1., selected.top - 1.),
        (selected.right(), selected.top - 1.),
    ] {
        assert_eq!(
            painted_color(&mut runner, outside),
            list_background,
            "{outside:?}"
        );
    }
}
