use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

use freya_testing::prelude::TestingRunner;
use image::{ImageFormat, Rgb, RgbImage};
use tempfile::TempDir;
use zip::ZipArchive;

use super::saving::{FakeDialog, press_save};
use super::sheet_view::{
    drop_files, label_area, plain_png, sheet_area, show_sheet_with_dialogs, start_new_sheet,
};

const WINDOW: (f32, f32) = (1024., 768.);

fn thumbnail(path: &Path) -> RgbImage {
    let bytes = fs::read(path).unwrap();
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut jpeg = Vec::new();
    zip.by_name("thumbnail.jpg")
        .expect("missing thumbnail.jpg")
        .read_to_end(&mut jpeg)
        .unwrap();
    image::load_from_memory_with_format(&jpeg, ImageFormat::Jpeg)
        .expect("thumbnail.jpg is not a JPEG")
        .to_rgb8()
}

fn saving_to_a_file(dir: &TempDir, sheet: (u32, u32)) -> (TestingRunner, PathBuf) {
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let runner = show_sheet_with_dialogs(dir.path(), WINDOW, sheet, 1., dialog.dialogs());
    (runner, path)
}

fn saved_thumbnail(sheet: (u32, u32)) -> RgbImage {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = saving_to_a_file(&dir, sheet);
    press_save(&mut runner);
    thumbnail(&path)
}

// 保存したファイルの`thumbnail.jpg`は、台紙の縦横の比を保ち、長い辺が256pxである。縦長の台紙も、横長の台紙も同じである。
#[test]
fn thumbnail_keeps_the_ratio_of_the_sheet_with_the_long_side_of_256_pixels() {
    for (sheet, expected) in [((1192, 1684), (181, 256)), ((600, 400), (256, 171))] {
        assert_eq!(saved_thumbnail(sheet).dimensions(), expected, "{sheet:?}");
    }
}

fn is_near(pixel: Rgb<u8>, color: [u8; 3]) -> bool {
    pixel
        .0
        .iter()
        .zip(color)
        .all(|(channel, expected)| channel.abs_diff(expected) <= 24)
}

// `thumbnail.jpg`には、書き出しと同じく、オブジェクトが台紙の上の同じ所に描かれる。台紙の真ん中に置いた200pxの赤い画像は、サムネイルでも真ん中にあり、その外は台紙の白である。
#[test]
fn object_is_drawn_in_the_thumbnail_at_its_place_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = saving_to_a_file(&dir, (600, 400));
    let red = plain_png(dir.path(), "red.png", 200, [220, 30, 30]);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[red], center);

    press_save(&mut runner);

    let thumbnail = thumbnail(&path);
    let scale = 256. / 600.;
    let at = |x: f32, y: f32| *thumbnail.get_pixel((x * scale) as u32, (y * scale) as u32);
    for (x, y) in [(300., 200.), (215., 115.), (385., 285.)] {
        assert!(
            is_near(at(x, y), [220, 30, 30]),
            "({x}, {y}): {:?}",
            at(x, y)
        );
    }
    for (x, y) in [(185., 200.), (415., 200.), (300., 85.), (300., 315.)] {
        assert!(
            is_near(at(x, y), [255, 255, 255]),
            "({x}, {y}): {:?}",
            at(x, y)
        );
    }
}

// `thumbnail.jpg`は、保存するたびに作り直される。赤い画像の上に青い画像を置いて保存し直すと、サムネイルの真ん中は青になる。
#[test]
fn thumbnail_is_drawn_again_at_each_save() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = saving_to_a_file(&dir, (600, 400));
    let center = sheet_area(&runner).center();
    let red = plain_png(dir.path(), "red.png", 200, [220, 30, 30]);
    drop_files(&mut runner, &[red], center);
    press_save(&mut runner);
    let blue = plain_png(dir.path(), "blue.png", 200, [30, 30, 220]);
    drop_files(&mut runner, &[blue], center);

    press_save(&mut runner);

    let middle = *thumbnail(&path).get_pixel(128, 85);
    assert!(is_near(middle, [30, 30, 220]), "{middle:?}");
}

// とても細い台紙でも、`thumbnail.jpg`が入る。短い辺は、0pxにならず、1pxである。
#[test]
fn thumbnail_of_a_very_thin_sheet_is_one_pixel_wide() {
    assert_eq!(saved_thumbnail((1, 600)).dimensions(), (1, 256));
}

const SHEET_COLOR: [u8; 3] = [48, 96, 160];

fn saved_thumbnail_of_a_colored_sheet(sheet: (u32, u32)) -> RgbImage {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let [red, green, blue] = SHEET_COLOR;
    fs::write(
        dir.path().join("settings.json"),
        format!(
            r##"{{"sheet_width": {}, "sheet_height": {}, "background": "#{red:02x}{green:02x}{blue:02x}"}}"##,
            sheet.0, sheet.1
        ),
    )
    .unwrap();
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., dialog.dialogs());
    let create = label_area(&runner, |label| label == "作成").expect("missing the create button");
    runner.click_cursor((f64::from(create.center().0), f64::from(create.center().1)));
    runner.sync_and_update();
    runner.sync_and_update();
    press_save(&mut runner);
    thumbnail(&path)
}

// 何も置いていない台紙の`thumbnail.jpg`は、端まで、台紙の色である。
#[test]
fn thumbnail_of_a_plain_sheet_has_the_color_of_the_sheet_up_to_its_edges() {
    for sheet in [(1192, 1684), (600, 400)] {
        let thumbnail = saved_thumbnail_of_a_colored_sheet(sheet);

        let off = thumbnail
            .enumerate_pixels()
            .find(|(_, _, pixel)| !is_near(**pixel, SHEET_COLOR));
        assert_eq!(off, None, "{sheet:?}");
    }
}
