use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::drag;
use super::format_dialog::{choice, is_dialog_shown, press_choice};
use super::format_spacing::dialog_area;
use super::object_panel::panel_area;
use super::resizing::drag_handle;
use super::selection::frame_areas;
use super::sheet_view::{
    Area, assert_near, cancelled_dialogs, label_area, show_sheet, start_new_sheet, toolbar_area,
};
use super::text::{add_sample_text, click, items, text_areas};
use super::typing::type_characters;

const TITLE: &str = "文字の書式";
const CREATE: &str = "作成";
const BOLD: &str = "太字";
const LEFT_HANDLE: &str = "左のハンドル";
const SHADOW: &str = "影";
const LOW_WINDOW: f32 = 260.;

fn show_default_sheet(dir: &TempDir, window: (f32, f32)) -> TestingRunner {
    let mut runner = start_new_sheet(dir.path(), window, 1., cancelled_dialogs());
    let create = label_area(&runner, |text| text == CREATE).expect("missing the create button");
    click(&mut runner, create.center());
    runner
}

fn assert_at_the_first_place(runner: &TestingRunner, window: (f32, f32)) {
    let dialog = dialog_area(runner);
    let panel = panel_area(runner);
    let toolbar = toolbar_area(runner);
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

// 最初に出るダイアログは、右の端がオブジェクトパネルの左の端のすぐ左に、上の端がツールバーのすぐ下にある。すき間は16px以下で、右と上で同じである。ウィンドウの大きさを変えて確かめる。
#[test]
fn first_place_is_left_of_the_object_panel_and_under_the_toolbar() {
    for window in [(1024., 768.), (1400., 900.)] {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), window, (600, 400));

        add_sample_text(&mut runner);

        assert_at_the_first_place(&runner, window);
    }
}

// 最小の大きさのウィンドウでも、最初に出るダイアログは、オブジェクトパネルの左で、ツールバーの下に出る。左右の端と下の端、タイトルと「閉じる」は、ウィンドウの中にある。
#[test]
fn first_place_stays_inside_the_smallest_window() {
    let dir = TempDir::new().unwrap();
    let window = sss_zine_ui::MIN_WINDOW_SIZE;
    let mut runner = show_sheet(dir.path(), window, (600, 400));

    add_sample_text(&mut runner);

    let dialog = dialog_area(&runner);
    let panel = panel_area(&runner);
    let toolbar = toolbar_area(&runner);
    assert!(
        dialog.left >= 0. && dialog.right() <= panel.left,
        "{dialog:?} {panel:?}"
    );
    assert!(dialog.top >= toolbar.bottom(), "{dialog:?} {toolbar:?}");
    assert!(dialog.bottom() <= window.1, "{dialog:?} {window:?}");
    for name in [TITLE, "閉じる"] {
        let area = label_area(&runner, |text| text == name).expect(name);
        assert!(area.left >= 0. && area.top >= 0., "{area:?}");
        assert!(
            area.bottom() <= window.1 && area.right() <= window.0,
            "{area:?}"
        );
    }
}

fn shown_name(runner: &TestingRunner) -> String {
    items(runner).remove(0).name
}

// 1024px×768pxのウィンドウで、既定の大きさの新しい台紙に足したばかりのテキストオブジェクトは、中央がダイアログに隠れない。ダイアログの欄を押した後で、中央を押して文字を打つと、文字が入る。ダイアログは閉じない。
#[test]
fn just_added_text_object_takes_a_press_at_its_centre_with_the_dialog_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_default_sheet(&dir, (1024., 768.));
    add_sample_text(&mut runner);
    press_choice(&mut runner, BOLD);
    let centre = text_areas(&runner)[0].center();
    assert!(!dialog_area(&runner).contains(centre));

    click(&mut runner, centre);
    type_characters(&mut runner, "x");

    assert_eq!(shown_name(&runner), "テキストx");
    assert!(is_dialog_shown(&runner));
}

// 1024px×768pxのウィンドウで、既定の大きさの新しい台紙に足したばかりのテキストオブジェクトは、ダイアログを開いたまま、左のハンドルをドラッグして幅を変えられる。右の端は動かない。ダイアログは閉じない。
#[test]
fn just_added_text_object_is_resized_by_its_left_handle_with_the_dialog_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_default_sheet(&dir, (1024., 768.));
    add_sample_text(&mut runner);
    let before = frame_areas(&runner)[0];

    drag_handle(&mut runner, LEFT_HANDLE, (-30., 0.));

    let after = frame_areas(&runner)[0];
    assert_near(after.left, before.left - 30.);
    assert_near(after.right(), before.right());
    assert!(is_dialog_shown(&runner));
}

fn left_grab_point(frame: Area) -> (f32, f32) {
    (frame.left - 4., frame.top + frame.height / 4.)
}

// 1024px×768pxのウィンドウで、600px×400pxの台紙に足したばかりのテキストオブジェクトは、ダイアログを開いたまま、左の辺の枠の線をつかんで動かせる。ダイアログは閉じず、動かない。
#[test]
fn just_added_text_object_is_moved_by_its_left_frame_line_with_the_dialog_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let before = frame_areas(&runner)[0];
    let dialog = dialog_area(&runner);
    let from = left_grab_point(before);

    drag(&mut runner, from, (from.0 - 40., from.1 + 30.));

    let after = frame_areas(&runner)[0];
    assert_near(after.left, before.left - 40.);
    assert_near(after.top, before.top + 30.);
    assert_eq!(dialog_area(&runner), dialog);
}

fn inside(outer: Area, inner: Area) -> bool {
    outer.top <= inner.top && inner.bottom() <= outer.bottom()
}

// 高さ260pxの低い窓では、書式のダイアログは窓の下端より下に出ない。ダイアログの上でホイールを回すと、窓の外にあった影の欄がダイアログの中に出てきて、押せる。
#[test]
fn shadow_comes_into_a_low_window_with_the_wheel_and_is_pressed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., LOW_WINDOW), (600, 400));
    add_sample_text(&mut runner);
    let dialog = dialog_area(&runner);
    assert!(dialog.bottom() <= LOW_WINDOW, "{dialog:?}");
    assert!(!inside(dialog, choice(&runner, SHADOW).unwrap().area));

    for _ in 0..20 {
        if inside(dialog, choice(&runner, SHADOW).unwrap().area) {
            break;
        }
        let at = (f64::from(dialog.left + 4.), f64::from(dialog.center().1));
        runner.scroll(at, (0., -40.));
        runner.sync_and_update();
    }
    let shadow = choice(&runner, SHADOW).unwrap().area;
    assert!(inside(dialog, shadow), "{dialog:?} {shadow:?}");
    press_choice(&mut runner, SHADOW);

    assert!(choice(&runner, SHADOW).unwrap().is_selected);
}
