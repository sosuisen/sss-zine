use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::drag;
use super::object_opacity::{Kind, opened};
use super::rotated_objects::two_color_file;
use super::rotated_selection::{Screen, handle_area, selected, turned};
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{painted_color, toolbar_area};
use super::zooming::press_with_shortcut_key;

const OVER_THE_TOP_LEFT: (i32, i32, u32, u32) = (-40, -30, 200, 100);
const HANDLE_COLOR: [u8; 3] = [255, 255, 255];

fn selected_over_the_top_left(dir: &TempDir, degrees: i32, zoom_outs: usize) -> TestingRunner {
    let extra = format!(r#", "rotation": {degrees}"#);
    let file = two_color_file(dir, Kind::Image, OVER_THE_TOP_LEFT, &extra);
    let mut runner = selected(dir, file);
    for _ in 0..zoom_outs {
        press_with_shortcut_key(&mut runner, "-");
        runner.sync_and_update();
    }
    runner
}

fn assert_close(actual: (f32, f32), expected: (f32, f32), degrees: i32) {
    assert!(
        (actual.0 - expected.0).abs() <= 1.5 && (actual.1 - expected.1).abs() <= 1.5,
        "{degrees}: {actual:?} is not {expected:?}"
    );
}

fn along_the_diagonal(from: (f32, f32), fixed: (f32, f32), length: f32) -> (f32, f32) {
    let (dx, dy) = (from.0 - fixed.0, from.1 - fixed.1);
    let ratio = length / dx.hypot(dy);
    (from.0 + dx * ratio, from.1 + dy * ratio)
}

fn is_outside_the_sheet(runner: &TestingRunner, point: (f32, f32)) -> bool {
    let top_left = Screen::of(runner).at((0., 0.));
    point.0 < top_left.0 || point.1 < top_left.1
}

// 台紙の外に出たリサイズのハンドルも、描かれる。台紙の左上からはみ出した画像の左上のハンドルを、0度で縮めて表示した台紙と、30度でもっと縮めて表示した台紙で確かめる。
#[test]
fn resize_handle_outside_the_sheet_is_drawn() {
    for (degrees, zoom_outs) in [(0, 1), (30, 2)] {
        let dir = TempDir::new().unwrap();
        let mut runner = selected_over_the_top_left(&dir, degrees, zoom_outs);
        let handle = handle_area(&runner, "左上のハンドル").center();
        assert!(
            is_outside_the_sheet(&runner, handle),
            "{degrees} {handle:?}"
        );

        let color = painted_color(&mut runner, handle);

        assert_eq!(color, HANDLE_COLOR, "{degrees}");
    }
}

// 台紙の外に出たリサイズのハンドルも、押して引ける。左上のハンドルを、対角線に沿って外へ25px引くと、ハンドルはポインターに付いて動き、反対の右下のハンドルは動かない。0度で縮めて表示した台紙と、30度でもっと縮めて表示した台紙で確かめる。
#[test]
fn resize_handle_outside_the_sheet_can_be_dragged() {
    for (degrees, zoom_outs) in [(0, 1), (30, 2)] {
        let dir = TempDir::new().unwrap();
        let mut runner = selected_over_the_top_left(&dir, degrees, zoom_outs);
        let pressed = handle_area(&runner, "左上のハンドル").center();
        assert!(
            is_outside_the_sheet(&runner, pressed),
            "{degrees} {pressed:?}"
        );
        let fixed = handle_area(&runner, "右下のハンドル").center();
        let to = along_the_diagonal(pressed, fixed, 25.);

        drag(&mut runner, pressed, to);

        assert_close(handle_area(&runner, "左上のハンドル").center(), to, degrees);
        assert_close(
            handle_area(&runner, "右下のハンドル").center(),
            fixed,
            degrees,
        );
    }
}

// 表示の範囲の外に出たリサイズのハンドルと選択の枠の線は、ツールバーの上に描かれない。ツールバーの高さに上の辺が来る画像を選択しても、左上のハンドルと、上の辺の線のすぐ外側に塗られる色は、選択する前と同じである。
#[test]
fn resize_handle_and_frame_beyond_the_view_are_not_drawn_over_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let probe = opened(
        &dir,
        two_color_file(&dir, Kind::Image, OVER_THE_TOP_LEFT, ""),
        &FakeDialog::default(),
    );
    let screen = Screen::of(&probe);
    let toolbar = toolbar_area(&probe).center();
    let top_left = screen.at((0., 0.));
    let y = ((toolbar.1 - top_left.1) / screen.scale).round() as i32;
    let file = two_color_file(&dir, Kind::Image, (100, y, 200, 100), "");
    let mut runner = opened(&dir, file, &FakeDialog::default());
    let screen = Screen::of(&runner);
    let handle = screen.at((100., y as f32));
    let line = screen.at((150., y as f32 - 1. / screen.scale));
    let before = [handle, line].map(|at| painted_color(&mut runner, at));

    click_item(&mut runner, 0);

    assert!(handle_area(&runner, "左上のハンドル").contains(handle));
    for at in [handle, line] {
        assert!(toolbar_area(&runner).contains(at), "{at:?}");
    }
    assert_eq!(
        [handle, line].map(|at| painted_color(&mut runner, at)),
        before
    );
}

// 台紙の外に出た選択の枠の線も、描かれる。台紙の左上からはみ出した画像の上の辺の、台紙の外にある所のすぐ外側（画面で1px）は、枠の色である。0度で縮めて表示した台紙と、30度でもっと縮めて表示した台紙で確かめる。
#[test]
fn selection_frame_outside_the_sheet_is_drawn() {
    for (degrees, zoom_outs) in [(0, 1), (30, 2)] {
        let dir = TempDir::new().unwrap();
        let mut runner = selected_over_the_top_left(&dir, degrees, zoom_outs);
        let screen = Screen::of(&runner);
        let (x, y, width, height) = OVER_THE_TOP_LEFT;
        let center = (x as f32 + width as f32 / 2., y as f32 + height as f32 / 2.);
        let on_the_line = (x as f32 + 20., y as f32 - 1. / screen.scale);
        let at = screen.at(turned(on_the_line, center, degrees as f32));
        assert!(is_outside_the_sheet(&runner, at), "{degrees} {at:?}");

        let color = painted_color(&mut runner, at);

        assert!(
            color[2] > 200 && color[1] > 80 && color[0] < 80,
            "{degrees}: {color:?} is not the color of the frame"
        );
    }
}

// 縮めて表示した台紙でも、150度回した画像の選択の枠の線は、回った上の辺のすぐ外側（画面で1px）に描かれる。
#[test]
fn selection_frame_of_an_image_turned_upside_down_is_drawn_in_place_on_a_zoomed_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = selected_over_the_top_left(&dir, 150, 2);
    let screen = Screen::of(&runner);
    let (x, y, width, height) = OVER_THE_TOP_LEFT;
    let center = (x as f32 + width as f32 / 2., y as f32 + height as f32 / 2.);
    let on_the_line = (x as f32 + 20., y as f32 - 1. / screen.scale);
    let at = screen.at(turned(on_the_line, center, 150.));

    let color = painted_color(&mut runner, at);

    assert!(screen.scale < 0.7, "{}", screen.scale);
    assert!(
        color[2] > 200 && color[1] > 80 && color[0] < 80,
        "{color:?} is not the color of the frame"
    );
}

// 選択の枠の線は台紙の外に描かれても、オブジェクトの絵は、今までどおり台紙の端で切られる。台紙の左上からはみ出した画像の、台紙の外にある所は、選択していても、画像から離れた台紙の左の外と同じ色である。0度で縮めて表示した台紙と、30度でもっと縮めて表示した台紙で確かめる。
#[test]
fn picture_of_a_selected_object_is_cut_at_the_edge_of_the_sheet() {
    for (degrees, zoom_outs) in [(0, 1), (30, 2)] {
        let dir = TempDir::new().unwrap();
        let mut runner = selected_over_the_top_left(&dir, degrees, zoom_outs);
        let screen = Screen::of(&runner);
        let (x, y, width, height) = OVER_THE_TOP_LEFT;
        let center = (x as f32 + width as f32 / 2., y as f32 + height as f32 / 2.);
        let in_the_picture = screen.at(turned(
            (x as f32 + 20., y as f32 + 30.),
            center,
            degrees as f32,
        ));
        assert!(
            is_outside_the_sheet(&runner, in_the_picture),
            "{degrees} {in_the_picture:?}"
        );
        let beside_the_sheet = screen.at((-30., 300.));

        let [picture, beside] =
            [in_the_picture, beside_the_sheet].map(|at| painted_color(&mut runner, at));

        assert_eq!(picture, beside, "{degrees}");
    }
}
