use std::{
    io::{Cursor, Read, Write},
    path::PathBuf,
};

use image::{ImageFormat, Rgb, RgbImage, codecs::jpeg::JpegEncoder};
use sss_zine_core::{Effect, Event, FileEffect, Model, ScreenEffect};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::images::model_with_sheet;
use super::support::encoded;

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

// JPEGとして読めない`thumbnail.jpg`のある保存のファイルも、読み解くと、保存した台紙と同じである。
#[test]
fn save_file_with_a_broken_thumbnail_reads_as_the_saved_sheet() {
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

// `thumbnail.jpg`は、画面が描いた絵を、品質85でJPEGにしたものである。
#[test]
fn thumbnail_is_a_jpeg_of_quality_85() {
    let mut model = model_with_sheet();
    let path = PathBuf::from("sample.zine");
    model.handle(Event::SavePathChosen(path.clone()));
    let drawn = RgbImage::from_fn(30, 20, |x, y| Rgb([(x * 8) as u8, (y * 12) as u8, 90]));

    let bytes = thumbnail_drawn(
        &mut model,
        path,
        Some(encoded(drawn.clone(), ImageFormat::Png)),
    );

    let mut expected = Vec::new();
    JpegEncoder::new_with_quality(&mut expected, 85)
        .encode_image(&drawn)
        .unwrap();
    assert_eq!(entry(&bytes, "thumbnail.jpg"), Some(expected));
}

// 最後に保存を頼んだファイルとは別のファイルのサムネイルが届いても、何も書かない。
#[test]
fn thumbnail_for_another_file_writes_nothing() {
    let mut model = model_with_sheet();
    model.handle(Event::SavePathChosen(PathBuf::from("sample.zine")));

    let effects = model.handle(Event::ThumbnailDrawn {
        path: PathBuf::from("other.zine"),
        png: None,
    });

    assert_eq!(effects, []);
}

// 台紙が作られる前にサムネイルを描いた結果が届くと、panicする。
#[test]
#[should_panic]
fn thumbnail_drawn_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::ThumbnailDrawn {
        path: PathBuf::from("sample.zine"),
        png: None,
    });
}
