use freya_testing::prelude::*;
use tempfile::TempDir;

use super::selection::{click_item, frame_areas};
use super::sheet_view::{
    Area, assert_near, drop_files, plain_png, sheet_area, show_sheet, wait_for_color,
};
use super::text::{add_sample_text, labelled_areas};

const HANDLES: [(&str, (f32, f32)); 8] = [
    ("左上のハンドル", (0., 0.)),
    ("上のハンドル", (0.5, 0.)),
    ("右上のハンドル", (1., 0.)),
    ("右のハンドル", (1., 0.5)),
    ("右下のハンドル", (1., 1.)),
    ("下のハンドル", (0.5, 1.)),
    ("左下のハンドル", (0., 1.)),
    ("左のハンドル", (0., 0.5)),
];
const RED: [u8; 3] = [255, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];

fn handle_areas(runner: &TestingRunner, name: &str) -> Vec<Area> {
    labelled_areas(runner, name)
}

fn handle_center(runner: &TestingRunner, name: &str) -> (f32, f32) {
    handle_areas(runner, name)[0].center()
}

// 選択されているテキストオブジェクトの選択の枠の、四隅と四辺の中央に、8つのハンドルが出る。ハンドルは、画面の上で8pxの四角で、中心が枠の角か辺の中央にある。
#[test]
fn selected_text_object_shows_eight_handles_on_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    add_sample_text(&mut runner);

    let frame = frame_areas(&runner)[0];
    for (name, (across, down)) in HANDLES {
        let handles = handle_areas(&runner, name);
        assert_eq!(handles.len(), 1, "{name}");
        let center = handles[0].center();
        assert_near(center.0, frame.left + frame.width * across);
        assert_near(center.1, frame.top + frame.height * down);
        assert_near(handles[0].width, 8.);
        assert_near(handles[0].height, 8.);
    }
}

// 画像を選択しているときは、ハンドルは出ない。選択されていないテキストオブジェクトにも、出ない。テキストオブジェクトを足してから画像をドロップすると、画像が選択される。
#[test]
fn image_and_text_object_that_is_not_selected_show_no_handle() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let file = plain_png(dir.path(), "sample.png", 50, RED);
    let center = sheet_area(&runner).center();

    drop_files(&mut runner, &[file], center);

    assert_eq!(frame_areas(&runner).len(), 1);
    for (name, _) in HANDLES {
        assert!(handle_areas(&runner, name).is_empty(), "{name}");
    }
}

// ハンドルは、上に重なった画像に隠れない。ハンドルの中は白い。テキストオブジェクトの左上の角に赤い画像を重ねてから、パネルでテキストオブジェクトを選択して確かめる。
#[test]
fn handle_is_not_hidden_by_an_image_above_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let frame = frame_areas(&runner)[0];
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    drop_files(&mut runner, &[file], (frame.left, frame.top));
    wait_for_color(&mut runner, (frame.left + 20., frame.top + 20.), RED);

    click_item(&mut runner, 1);

    let center = handle_center(&runner, "左上のハンドル");
    wait_for_color(&mut runner, center, WHITE);
}
