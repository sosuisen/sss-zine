use std::{
    fs,
    io::{Cursor, Read},
    path::Path,
};

use image::{ImageFormat, RgbImage};
use tempfile::TempDir;
use zip::ZipArchive;

use super::saving::{FakeDialog, press_save};
use super::sheet_view::show_sheet_with_dialogs;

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

fn saved_thumbnail(sheet: (u32, u32)) -> RgbImage {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, sheet, 1., dialog.dialogs());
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
