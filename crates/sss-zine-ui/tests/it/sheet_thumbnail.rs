use tempfile::TempDir;

use super::background::{NAVY, create, write_settings};
use super::background_image::{CLOSE, FIT, click_label, place};
use super::object_panel::panel_area;
use super::sheet_view::{
    Area, assert_near, cancelled_dialogs, drop_files, label_area, painted_color, plain_png,
    sheet_area, show_sheet, wait_for_color,
};
use super::text::labelled_areas;

const WINDOW: (f32, f32) = (1024., 768.);
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];
const SHEET_THUMBNAIL: &str = "台紙のサムネイル";

fn thumbnail_area(runner: &freya_testing::prelude::TestingRunner) -> Area {
    let areas = labelled_areas(runner, SHEET_THUMBNAIL);
    assert_eq!(areas.len(), 1, "{areas:?}");
    areas[0]
}

// 台紙の行で、台紙のサムネイルは「台紙」の左に並ぶ。サムネイルは、60px×60pxの枠いっぱいに、台紙の縦横比を保って描かれ、枠の真ん中にある。3000×1000の台紙は60×20、1000×3000の台紙は20×60で、2つのサムネイルの中心は同じ所にある。
#[test]
fn sheet_thumbnail_fills_a_box_of_60px_keeping_the_ratio() {
    let dir = TempDir::new().unwrap();
    let wide_runner = show_sheet(dir.path(), WINDOW, (3000, 1000));
    let tall_runner = show_sheet(dir.path(), WINDOW, (1000, 3000));

    let wide = thumbnail_area(&wide_runner);
    let tall = thumbnail_area(&tall_runner);
    assert_near(wide.width, 60.);
    assert_near(wide.height, 20.);
    assert_near(tall.width, 20.);
    assert_near(tall.height, 60.);
    assert_near(wide.center().0, tall.center().0);
    assert_near(wide.center().1, tall.center().1);
    for (runner, thumbnail) in [(&wide_runner, wide), (&tall_runner, tall)] {
        let sheet_label = label_area(runner, |label| label == "台紙").unwrap();
        assert!(
            thumbnail.right() <= sheet_label.left,
            "{thumbnail:?} {sheet_label:?}"
        );
        assert_near(thumbnail.center().1, sheet_label.center().1);
    }
}

// 台紙のサムネイルには、台紙の背景画像が描かれる。
#[test]
fn sheet_thumbnail_shows_the_background_image() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (600, 400), RED, FIT);
    click_label(&mut runner, CLOSE);
    let center = sheet_area(&runner).center();
    wait_for_color(&mut runner, center, RED);

    let thumbnail = thumbnail_area(&runner);
    assert_eq!(painted_color(&mut runner, thumbnail.center()), RED);
}

// 台紙のサムネイルには、オブジェクトは描かれない。背景色だけが描かれる。
#[test]
fn sheet_thumbnail_does_not_show_the_objects() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    let center = sheet_area(&runner).center();
    let file = plain_png(dir.path(), "sample.png", 600, RED);
    drop_files(&mut runner, &[file], center);
    wait_for_color(&mut runner, center, RED);

    let thumbnail = thumbnail_area(&runner);
    assert_eq!(painted_color(&mut runner, thumbnail.center()), WHITE);
}

// 横長の台紙のサムネイルは、幅60pxに縦横比を保って縮み、「設定」のボタンはパネルの中に残る。
#[test]
fn wide_sheet_thumbnail_is_60px_wide_and_keeps_the_settings_button_in_the_panel() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), WINDOW, (8000, 400));

    let thumbnail = thumbnail_area(&runner);
    let settings = label_area(&runner, |label| label == "設定").unwrap();
    let panel = panel_area(&runner);
    assert_near(thumbnail.width, 60.);
    assert_near(thumbnail.height, 3.);
    assert!(settings.right() <= panel.right(), "{settings:?} {panel:?}");
}

// 台紙のサムネイルは、台紙の背景色で塗られる。
#[test]
fn sheet_thumbnail_is_painted_with_the_background_color() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let mut runner = create(dir.path(), cancelled_dialogs());

    let thumbnail = thumbnail_area(&runner);
    assert_eq!(painted_color(&mut runner, thumbnail.center()), NAVY);
}
