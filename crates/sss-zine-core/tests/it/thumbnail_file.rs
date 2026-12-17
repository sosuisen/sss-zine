use std::{
    io::{Cursor, Read, Write},
    path::PathBuf,
};

use image::{ImageFormat, Rgb, RgbImage};
use sss_zine_core::{
    Effect, Event, FileEffect, MAX_SAVE_FILE_SIZE, Model, ScreenEffect, read_zine,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::images::{encoded, model_with_sheet};

fn entry(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut file = zip.by_name(name).ok()?;
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    Some(content)
}

fn thumbnail_drawn(model: &mut Model, path: PathBuf, png: Option<Vec<u8>>) -> Vec<u8> {
    let effects = model.handle(Event::ThumbnailDrawn { path, png });
    let [Effect::File(FileEffect::WriteSaveFile { bytes, .. })] = effects.as_slice() else {
        panic!("missing the effect that writes the file: {effects:?}");
    };
    bytes.clone()
}

// 保存の場所を選ぶと、台紙のサムネイルを描くよう画面に頼み、描かれた絵は、保存のファイルのルートに`thumbnail.jpg`として、同じ大きさと色のJPEGで入る。
#[test]
fn drawn_thumbnail_goes_to_the_root_of_the_save_file_as_jpeg() {
    let mut model = model_with_sheet();
    let sheet = model.sheet().unwrap().clone();
    let path = PathBuf::from("sample.zine");

    let effects = model.handle(Event::SavePathChosen(path.clone()));

    assert_eq!(
        effects,
        [Effect::Screen(ScreenEffect::DrawThumbnail {
            sheet,
            path: path.clone(),
        })]
    );
    let drawn = RgbImage::from_pixel(30, 20, Rgb([200, 40, 40]));
    let bytes = thumbnail_drawn(&mut model, path, Some(encoded(drawn, ImageFormat::Png)));
    let jpeg = entry(&bytes, "thumbnail.jpg").expect("missing thumbnail.jpg");
    let thumbnail = image::load_from_memory_with_format(&jpeg, ImageFormat::Jpeg)
        .unwrap()
        .to_rgb8();
    assert_eq!(thumbnail.dimensions(), (30, 20));
    let Rgb([r, g, b]) = *thumbnail.get_pixel(15, 10);
    assert!(
        r.abs_diff(200) <= 8 && g.abs_diff(40) <= 8 && b.abs_diff(40) <= 8,
        "{r} {g} {b}"
    );
}

// サムネイルが描けなかったときや、描かれた絵がPNGとして読めないときも、台紙は保存され、`thumbnail.jpg`だけがない。
#[test]
fn sheet_is_saved_without_a_thumbnail_that_could_not_be_drawn() {
    for png in [None, Some(b"not a png".to_vec())] {
        let mut model = model_with_sheet();
        let sheet = model.sheet().unwrap().clone();
        let path = PathBuf::from("sample.zine");
        model.handle(Event::SavePathChosen(path.clone()));

        let bytes = thumbnail_drawn(&mut model, path, png.clone());

        assert_eq!(entry(&bytes, "thumbnail.jpg"), None, "{png:?}");
        let read = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();
        assert_eq!(read.size(), sheet.size(), "{png:?}");
    }
}

// 開くときは`thumbnail.jpg`を読まない。JPEGとして読めない`thumbnail.jpg`のある保存のファイルも、同じ台紙として開ける。
#[test]
fn save_file_with_a_broken_thumbnail_opens_as_it_was_saved() {
    let mut model = model_with_sheet();
    let sheet = model.sheet().unwrap().clone();
    let path = PathBuf::from("sample.zine");
    model.handle(Event::SavePathChosen(path.clone()));
    let saved = thumbnail_drawn(&mut model, path, None);

    let mut source = ZipArchive::new(Cursor::new(saved.as_slice())).unwrap();
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        zip.raw_copy_file(source.by_index_raw(index).unwrap())
            .unwrap();
    }
    zip.start_file("thumbnail.jpg", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"not a jpeg").unwrap();
    let bytes = zip.finish().unwrap().into_inner();

    assert_eq!(read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap(), sheet);
}
