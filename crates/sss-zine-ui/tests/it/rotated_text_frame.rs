use std::path::PathBuf;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::object_opacity::{Color, Kind, rendered, zine};
use super::opening::press_open;
use super::rotated_objects::two_color_file;
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{sheet_area, show_sheet_with_dialogs};

const WINDOW: (f32, f32) = (1024., 768.);
const SELECTION: Color = [0, 120, 255];
// The frame is 160x40 with its center at (150, 200), on the left of the text format dialog.
const FRAME: (i32, i32, u32, u32) = (70, 180, 160, 40);
const CENTER: (f32, f32) = (150., 200.);

fn file_of(dir: &TempDir, kind: Kind, degrees: i32) -> PathBuf {
    let (x, y, width, height) = FRAME;
    match kind {
        Kind::Text => zine(
            dir.path(),
            "",
            &[format!(
                r##"{{"type": "text", "x": {x}, "y": {y}, "width": {width}, "height": {height}, "font_size": 32, "bold": true, "color": "#000000", "text": "HHH", "rotation": {degrees}}}"##
            )],
            &[],
        ),
        _ => two_color_file(dir, kind, FRAME, &format!(r#", "rotation": {degrees}"#)),
    }
}

fn selected_at_display_scale(dir: &TempDir, file: PathBuf, display_scale: f32) -> TestingRunner {
    let dialog = FakeDialog::opening(file);
    let mut runner = show_sheet_with_dialogs(
        dir.path(),
        (WINDOW.0 * display_scale, WINDOW.1 * display_scale),
        (600, 400),
        f64::from(display_scale),
        dialog.dialogs(),
    );
    press_open(&mut runner);
    click_item(&mut runner, 0);
    runner.sync_and_update();
    runner
}

fn on_the_line_above_the_top(
    runner: &TestingRunner,
    degrees: i32,
    along: f32,
    display_scale: f32,
) -> (f32, f32) {
    let sheet = sheet_area(runner);
    let scale = sheet.width / 600.;
    let (sin, cos) = (degrees as f32).to_radians().sin_cos();
    let across = -(FRAME.3 as f32) / 2.;
    let center = (sheet.left + CENTER.0 * scale, sheet.top + CENTER.1 * scale);
    let edge = (
        center.0 + (along * cos - across * sin) * scale,
        center.1 + (along * sin + across * cos) * scale,
    );
    (edge.0 + sin * display_scale, edge.1 - cos * display_scale)
}

fn is_selection(color: Color) -> bool {
    (0..3).all(|i| (i32::from(color[i]) - i32::from(SELECTION[i])).abs() <= 40)
}

// 画面の倍率が1でなくても、回したオブジェクトの選択の線は、ハンドルと同じ、回ったモデルの枠の上辺に沿って描かれる。テキスト、画像、描画オブジェクトのどれでも同じである。
#[test]
fn selection_line_of_a_turned_object_follows_the_turned_frame_at_other_display_scales() {
    for display_scale in [1., 1.25, 1.75] {
        for kind in [Kind::Text, Kind::Image, Kind::Drawing] {
            for degrees in [45, 120] {
                let dir = TempDir::new().unwrap();
                let file = file_of(&dir, kind, degrees);
                let mut runner = selected_at_display_scale(&dir, file, display_scale);
                let picture = rendered(&mut runner);
                for along in [-40., 40.] {
                    let at = on_the_line_above_the_top(&runner, degrees, along, display_scale);
                    let color = picture.get_pixel(at.0 as u32, at.1 as u32).0;
                    assert!(
                        is_selection(color),
                        "{kind:?} at {degrees} degrees on a display scaled by {display_scale}, {along} along the top: {color:?} at {at:?}"
                    );
                }
            }
        }
    }
}
