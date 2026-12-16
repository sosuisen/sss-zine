use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, press, put, role_areas};
use super::sheet_view::{Area, area_of, show_sheet};
use super::text::items;

struct Line {
    text: String,
    area: Area,
}

fn lines_in(runner: &TestingRunner, areas: &[Area]) -> Vec<Line> {
    let mut lines: Vec<Line> = runner.find_many(|node, element| {
        let label = Label::try_downcast(element)?;
        let area = area_of(&node);
        (area.width > 0. && areas.iter().any(|outer| outer.contains(area.center()))).then(|| Line {
            text: label.text.to_string(),
            area,
        })
    });
    lines.sort_by(|a, b| a.area.top.total_cmp(&b.area.top));
    lines
}

fn menu_names(runner: &TestingRunner) -> Vec<String> {
    lines_in(runner, &role_areas(runner, AccessibilityRole::Menu))
        .into_iter()
        .map(|line| line.text)
        .collect()
}

fn item_lines(runner: &TestingRunner, index: usize) -> Vec<Line> {
    lines_in(runner, &[items(runner)[index].area])
}

fn assert_item_is_named(runner: &TestingRunner, index: usize, name: &str) {
    let lines = item_lines(runner, index);
    let [above, shown] = &lines[..] else {
        panic!("two lines");
    };
    assert_eq!(shown.text, name);
    assert!(
        above.area.bottom() <= shown.area.top + 1.,
        "{:?} {:?}",
        above.area,
        shown.area
    );
    assert_eq!(items(runner)[index].name, name);
}

// 描画オブジェクトの項目の2行目には、その描画関数の表示名が出る。「図形を追加」のメニューの項目と同じ文字である。項目の名前も同じである。
#[test]
fn item_of_a_drawing_shows_the_name_that_the_menu_shows_for_its_function() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    let in_menu = menu_names(&runner);
    assert_eq!(in_menu, [PROBE_NAME]);

    press(&mut runner, &in_menu[0]);

    assert_item_is_named(&runner, 0, &in_menu[0]);
}
