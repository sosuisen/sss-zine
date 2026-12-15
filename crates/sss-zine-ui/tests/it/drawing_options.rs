use freya_testing::prelude::*;
use tempfile::TempDir;

use super::drawing_menu::{PANEL, PROBE, PROBE_NAME, open_menu, press, put};
use super::sheet_view::{Area, label_area, show_sheet};
use super::text::labelled_areas;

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
