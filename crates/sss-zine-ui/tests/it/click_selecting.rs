use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::deselecting::button;
use super::selection::frame_areas;
use super::sheet_view::{
    Area, area_of, drop_files, image_areas, label_area, plain_png, scale_label, sheet_area,
    show_sheet,
};
use super::text::add_sample_text;
use super::waiting::settle;

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const OBJECTS: &str = "オブジェクト";

fn show_two_images(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let sheet = sheet_area(&runner);
    let files = [
        plain_png(dir.path(), "red.png", 60, RED),
        plain_png(dir.path(), "blue.png", 60, BLUE),
    ];
    drop_files(
        &mut runner,
        &files[..1],
        (sheet.left + 100., sheet.top + 100.),
    );
    drop_files(
        &mut runner,
        &files[1..],
        (sheet.left + 300., sheet.top + 100.),
    );
    settle(&mut runner);
    runner
}

fn click(runner: &mut TestingRunner, (x, y): (f32, f32)) {
    runner.click_cursor((f64::from(x), f64::from(y)));
    settle(runner);
}

fn assert_selected(runner: &TestingRunner, object: Area) {
    let frames = frame_areas(runner);
    assert_eq!(frames.len(), 1, "{frames:?}");
    let frame = frames[0];
    assert!(
        (frame.center().0 - object.center().0).abs() <= 1.
            && (frame.center().1 - object.center().1).abs() <= 1.,
        "{frame:?} {object:?}"
    );
}

// 台紙の上で、選ばれていないオブジェクトをクリックすると、そのオブジェクトが選ばれる。2枚目が選ばれているときに、1枚目をクリックして確かめる。
#[test]
fn clicking_an_object_on_the_sheet_selects_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let images = image_areas(&runner);
    assert_selected(&runner, images[1]);

    click(&mut runner, images[0].center());

    assert_selected(&runner, images[0]);
}

// オブジェクトのない台紙の上をクリックすると、選択が外れる。
#[test]
fn clicking_the_sheet_where_no_object_is_clears_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let sheet = sheet_area(&runner);

    click(&mut runner, (sheet.left + 200., sheet.bottom() - 20.));

    assert!(frame_areas(&runner).is_empty());
    assert!(!button(&runner, "選択解除").is_enabled);
}

// 台紙の外の、台紙のまわりの表示の範囲をクリックすると、選択が外れる。
#[test]
fn clicking_around_the_sheet_clears_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let sheet = sheet_area(&runner);
    assert!(sheet.left > 20., "{sheet:?}");

    click(&mut runner, (sheet.left / 2., sheet.center().1));

    assert!(frame_areas(&runner).is_empty());
}

// ツールバーとオブジェクトパネルの、ボタンのない所をクリックしても、選択は変わらない。
#[test]
fn clicking_the_toolbar_or_the_panel_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let selected = image_areas(&runner)[1];

    let scale = scale_label(&runner).0.center();
    let title = label_area(&runner, |text| text == OBJECTS)
        .unwrap()
        .center();

    click(&mut runner, scale);
    click(&mut runner, title);

    assert_selected(&runner, selected);
}

// 台紙の上に出たダイアログの、欄のない所をクリックしても、選択は変わらない。テキストオブジェクトの書式のダイアログで確かめる。
#[test]
fn clicking_a_dialog_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let selected = frame_areas(&runner)[0];
    let dialog = runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::Dialog)
                .then(|| area_of(&node))
        })
        .expect("missing the dialog");

    click(&mut runner, (dialog.left + 3., dialog.bottom() - 3.));

    assert_selected(&runner, selected);
}
