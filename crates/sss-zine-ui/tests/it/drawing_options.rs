use freya_testing::prelude::*;
use tempfile::TempDir;

use super::drawing_menu::{PANEL, PROBE, PROBE_NAME, open_menu, press, put};
use super::format_dialog::press_deselect;
use super::selection::click_item;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, label_area, show_sheet};
use super::text::{labelled_areas, press_add_text};

const OPTIONS: &str = "描画オプションパネル";
const DESCRIPTION: &str = "Does what the test asks for.";

fn with_drawing(dir: &TempDir) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    runner
}

fn options_panel(runner: &TestingRunner) -> Option<Area> {
    labelled_areas(runner, OPTIONS).first().copied()
}

fn inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

// 描画オブジェクトを追加すると、選択され、オブジェクトパネルの下の部分に、描画オプションパネルが出る。パネルには、描画関数の表示名と解説が出る。
#[test]
fn adding_a_drawing_shows_its_option_panel_in_the_object_panel() {
    let dir = TempDir::new().unwrap();

    let runner = with_drawing(&dir);

    let objects = labelled_areas(&runner, PANEL)[0];
    let options = options_panel(&runner).expect("missing the option panel");
    assert!(inside(objects, options), "{objects:?} {options:?}");
    assert!(
        options.top > objects.top + objects.height / 3.,
        "{objects:?} {options:?}"
    );
    let name = label_area(&runner, |text| text == PROBE_NAME).unwrap();
    let description = label_area(&runner, |text| text == DESCRIPTION).unwrap();
    assert!(inside(options, name), "{options:?} {name:?}");
    assert!(inside(options, description), "{options:?} {description:?}");
}

// 選択を解除するか、ほかのオブジェクトを選択すると、描画オプションパネルは消える。描画オブジェクトを選択し直すと、また出る。
#[test]
fn option_panel_is_shown_only_while_a_drawing_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    press_deselect(&mut runner);
    assert!(options_panel(&runner).is_none());
    click_item(&mut runner, 0);
    assert!(options_panel(&runner).is_some());
    press_add_text(&mut runner);
    assert!(options_panel(&runner).is_none());
}

const LABELS: [&str; 5] = ["Mode", "POINTS", "Ratio", "Fill", "Seed"];

// 入力欄は、フィールドの定義の順に、上から下へ縦に並ぶ。表示名、解説、ラベルと入力欄の順で、どれもパネルの中にある。
#[test]
fn inputs_are_listed_from_top_to_bottom_in_the_order_of_the_fields() {
    let dir = TempDir::new().unwrap();

    let runner = with_drawing(&dir);

    let options = options_panel(&runner).unwrap();
    let description = label_area(&runner, |text| text == DESCRIPTION).unwrap();
    let groups: Vec<Area> = LABELS
        .iter()
        .map(|name| group_area(&runner, name).unwrap_or_else(|| panic!("missing: {name}")))
        .collect();
    assert!(
        description.bottom() <= groups[0].top,
        "{description:?} {groups:?}"
    );
    for pair in groups.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top, "{groups:?}");
    }
    assert!(
        groups.iter().all(|group| inside(options, *group)),
        "{options:?} {groups:?}"
    );
}
