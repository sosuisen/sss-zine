use freya_testing::prelude::*;
use tempfile::TempDir;

use super::object_opacity::Kind;
use super::rotated_objects::two_color_file;
use super::rotated_selection::{Screen, handle_area, selected};
use super::sheet_view::painted_color;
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
