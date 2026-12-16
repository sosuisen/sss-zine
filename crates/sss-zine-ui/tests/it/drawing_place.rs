use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::drag;
use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, press, put};
use super::drawing_options::options_dialog;
use super::object_panel::panel_area;
use super::resizing::drag_handle;
use super::selection::frame_areas;
use super::sheet_view::{
    assert_near, cancelled_dialogs, label_area, show_sheet, start_new_sheet, toolbar_area,
};
use super::text::click;

const CREATE: &str = "作成";
const LEFT_HANDLE: &str = "左のハンドル";

fn add_drawing(runner: &mut TestingRunner) {
    open_menu(runner);
    press(runner, PROBE_NAME);
}

fn show_drawing(dir: &TempDir, window: (f32, f32)) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), window, (600, 400));
    add_drawing(&mut runner);
    runner
}

fn show_drawing_on_a_default_sheet(dir: &TempDir) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs());
    let create = label_area(&runner, |text| text == CREATE).expect("missing the create button");
    click(&mut runner, create.center());
    add_drawing(&mut runner);
    runner
}

// 最初に出る「描画オプション」のダイアログは、右の端がオブジェクトパネルの左の端のすぐ左に、上の端がツールバーのすぐ下にある。すき間は16px以下で、右と上で同じである。ウィンドウの大きさを変えて確かめる。
#[test]
fn first_place_is_left_of_the_object_panel_and_under_the_toolbar() {
    for window in [(1024., 768.), (1400., 900.)] {
        let dir = TempDir::new().unwrap();

        let runner = show_drawing(&dir, window);

        let dialog = options_dialog(&runner).expect("missing the options dialog");
        let panel = panel_area(&runner);
        let toolbar = toolbar_area(&runner);
        let side_gap = panel.left - dialog.right();
        let top_gap = dialog.top - toolbar.bottom();
        assert!(
            (0. ..=16.).contains(&side_gap),
            "{window:?} {dialog:?} {panel:?}"
        );
        assert!(
            (0. ..=16.).contains(&top_gap),
            "{window:?} {dialog:?} {toolbar:?}"
        );
        assert_eq!(side_gap, top_gap, "{window:?} {dialog:?}");
    }
}

// 最小の大きさのウィンドウでも、最初に出るダイアログは、オブジェクトパネルの左で、ツールバーの下に出る。左右の端と下の端は、ウィンドウの中にある。
#[test]
fn first_place_stays_inside_the_smallest_window() {
    let dir = TempDir::new().unwrap();
    let window = sss_zine_ui::MIN_WINDOW_SIZE;

    let runner = show_drawing(&dir, window);

    let dialog = options_dialog(&runner).expect("missing the options dialog");
    let panel = panel_area(&runner);
    let toolbar = toolbar_area(&runner);
    assert!(
        dialog.left >= 0. && dialog.right() <= panel.left,
        "{dialog:?} {panel:?}"
    );
    assert!(dialog.top >= toolbar.bottom(), "{dialog:?} {toolbar:?}");
    assert!(dialog.bottom() <= window.1, "{dialog:?} {window:?}");
}

// 1024px×768pxのウィンドウで、既定の大きさの新しい台紙に足したばかりの描画オブジェクトは、中央がダイアログに隠れない。ダイアログを開いたまま、中央をつかんで動かせる。ダイアログは閉じず、動かない。
#[test]
fn just_added_drawing_is_moved_by_its_centre_with_the_dialog_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_drawing_on_a_default_sheet(&dir);
    let before = frame_areas(&runner)[0];
    let dialog = options_dialog(&runner).expect("missing the options dialog");
    let centre = before.center();
    assert!(!dialog.contains(centre), "{dialog:?} {before:?}");

    drag(&mut runner, centre, (centre.0 - 40., centre.1 + 30.));

    let after = frame_areas(&runner)[0];
    assert_near(after.left, before.left - 40.);
    assert_near(after.top, before.top + 30.);
    assert_eq!(options_dialog(&runner), Some(dialog));
}

// 1024px×768pxのウィンドウで、既定の大きさの新しい台紙に足したばかりの描画オブジェクトは、ダイアログを開いたまま、左のハンドルをドラッグして幅を変えられる。右の端は動かない。ダイアログは閉じない。
#[test]
fn just_added_drawing_is_resized_by_its_left_handle_with_the_dialog_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_drawing_on_a_default_sheet(&dir);
    let before = frame_areas(&runner)[0];

    drag_handle(&mut runner, LEFT_HANDLE, (-30., 0.));

    let after = frame_areas(&runner)[0];
    assert_near(after.left, before.left - 30.);
    assert_near(after.right(), before.right());
    assert!(options_dialog(&runner).is_some());
}
