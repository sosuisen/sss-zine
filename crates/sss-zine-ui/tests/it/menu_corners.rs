use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, press, put, role_areas};
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, show_sheet, start_new_sheet,
};
use super::text::click;
use super::waiting::settle;

const FILE: &str = "ファイル";
const A4: &str = "A4(144dpi) - 1192x1684";
const CREATE: &str = "作成";
const FOLDER: &str = "shapes";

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
    settle(runner);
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

// メニューの項目に乗ると、その行は、乗っていないほかの行より明るい色になる。「図形を追加」のメニューで、関数の行に乗り、フォルダーの行と比べる。
#[test]
fn hovered_item_is_brighter_than_the_other_rows() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_add_shape_menu(&dir);
    let row = row_with(&runner, PROBE_NAME);
    let other = row_with(&runner, FOLDER);
    assert!(other.top >= row.bottom() || row.top >= other.bottom());

    hover(&mut runner, row.center());

    let hovered = painted_color(&mut runner, (row.left + 1.5, row.center().1));
    let plain = painted_color(&mut runner, (other.left + 1.5, other.center().1));
    assert!(
        hovered
            .iter()
            .zip(plain)
            .all(|(hovered, plain)| u32::from(*hovered) >= u32::from(plain) + 15),
        "{hovered:?} {plain:?}"
    );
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

// 台紙サイズの規定値のプルダウンで、選ばれている項目の色は、角が丸くなく、行の左端と右端の隅まで付く。一覧の外枠の丸い角の内側には、その色は付かない。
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
    let selected_color = painted_color(&mut runner, (selected.left + 1.5, selected.center().1));
    let list = rounded_list_around(&runner, &selected);
    for corner in corners_inside(&list) {
        assert_ne!(
            painted_color(&mut runner, corner),
            selected_color,
            "{corner:?} of {list:?}"
        );
    }
}

fn rounded_list_around(runner: &TestingRunner, row: &Area) -> Area {
    let lists: Vec<Area> = runner.find_many(|node, element| {
        Rect::try_downcast(element)
            .filter(|rect| rect.style.corner_radius != CornerRadius::default())
            .map(|_| area_of(&node))
            .filter(|area| {
                area.contains((row.left, row.top))
                    && area.contains((row.right() - 1., row.bottom() - 1.))
            })
    });
    lists
        .into_iter()
        .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
        .expect("missing the list around the row")
}

fn corner_radii(runner: &TestingRunner, role: AccessibilityRole) -> Vec<CornerRadius> {
    runner.find_many(|_, element| {
        (element.accessibility().builder.role() == role)
            .then(|| Rect::try_downcast(element).map(|rect| rect.style.corner_radius))
            .flatten()
    })
}

// 「図形を追加」のメニュー、サブメニュー、それらの項目は、どれも角の丸みが0である。
#[test]
fn menus_submenus_and_their_items_have_no_corner_radius() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), "shapes/round/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, "shapes");
    press(&mut runner, "round");

    let menus = corner_radii(&runner, AccessibilityRole::Menu);
    let items = corner_radii(&runner, AccessibilityRole::MenuItem);

    assert_eq!(menus.len(), 3);
    assert_eq!(items.len(), 4);
    for radius in menus.into_iter().chain(items) {
        assert_eq!(radius, CornerRadius::new_all(0.));
    }
}

// OSの強調の色が変わると、テーマの強調の色で塗る「作成」のボタンも、その色に変わる。
#[test]
fn buttons_follow_a_change_of_the_accent_color_of_the_os() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs());
    let label = label_area(&runner, |label| label == CREATE).expect("missing the create button");

    runner.run_in(|| {
        Platform::get()
            .current_window()
            .accent_color
            .set(AccentColor(Some(Srgba {
                red: 0.,
                green: 0.5,
                blue: 0.,
                alpha: 1.,
            })));
    });
    settle(&mut runner);

    assert_eq!(
        painted_color(&mut runner, (label.left - 4., label.center().1)),
        [0, 128, 0]
    );
}
