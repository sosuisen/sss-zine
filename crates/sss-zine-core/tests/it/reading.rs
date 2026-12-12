use std::io::{Cursor, Write};

use image::{ImageBuffer, ImageFormat, RgbImage, Rgba, RgbaImage};
use serde_json::{Value, json};
use sss_zine_core::{ReadZineError, read_zine};
use zip::{ZipWriter, write::SimpleFileOptions};

use super::images::encoded;

fn zip_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in entries {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn rgba_png(width: u32, height: u32) -> Vec<u8> {
    encoded(RgbaImage::new(width, height), ImageFormat::Png)
}

fn file_of(manifest: &Value) -> Vec<u8> {
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/1.png", rgba_png(4, 3)),
    ])
}

fn file_with_image(image: Vec<u8>) -> Vec<u8> {
    zip_of(&[
        ("manifest.json", manifest().to_string().into_bytes()),
        ("images/1.png", image),
    ])
}

fn assert_invalid(file: &[u8], case: &str) {
    assert_eq!(
        read_zine(file).unwrap_err(),
        ReadZineError::Invalid,
        "{case}"
    );
}

fn manifest() -> Value {
    json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [
            {
                "type": "image",
                "x": 40, "y": 60, "width": 4, "height": 3,
                "file": "images/1.png",
                "name": "sample.png"
            },
            {
                "type": "text",
                "x": -100, "y": 200, "width": 400, "height": 120,
                "font_size": 32,
                "text": "sample"
            }
        ]
    })
}

fn changed(pointer: &str, value: Value) -> Value {
    let mut manifest = manifest();
    *manifest.pointer_mut(pointer).unwrap() = value;
    manifest
}

fn without(pointer: &str, key: &str) -> Value {
    let mut manifest = manifest();
    let object = manifest.pointer_mut(pointer).unwrap();
    object.as_object_mut().unwrap().remove(key).unwrap();
    manifest
}

// 手で作った保存のファイルも、形式のとおりなら読み解ける。この下のテストは、このファイルを少しずつ変えて確かめる。
#[test]
fn file_made_by_hand_in_the_format_is_read() {
    let sheet = read_zine(&file_of(&manifest())).unwrap();

    assert_eq!((sheet.size().width(), sheet.size().height()), (1200, 1600));
    let image = sheet.objects()[0].as_image().unwrap();
    assert_eq!((image.x(), image.y()), (40, 60));
    assert_eq!((image.width(), image.height()), (4, 3));
    assert_eq!(image.file_name(), "sample.png");
    let text = sheet.objects()[1].as_text().unwrap();
    assert_eq!((text.x(), text.y()), (-100, 200));
    assert_eq!((text.width(), text.height()), (400, 120));
    assert_eq!(text.font_size(), 32);
    assert_eq!(text.text(), "sample");
}

// 形式の番号が、アプリの知っている番号より大きいファイルは、ほかの誤りと区別できる誤りになる。番号のほかの項目が形式に合わなくても、同じである。
#[test]
fn file_of_a_newer_version_is_told_apart() {
    let newer = changed("/version", json!(2));
    let newer_and_strange = json!({ "version": 3, "pages": [] });

    for manifest in [newer, newer_and_strange] {
        assert_eq!(
            read_zine(&file_of(&manifest)).unwrap_err(),
            ReadZineError::NewerVersion,
            "{manifest}"
        );
    }
}

// 形式の番号が1以上の整数でないファイルは、読み解けない。番号がない、0、負の数、小数、文字列のときである。
#[test]
fn file_without_a_version_from_1_is_refused() {
    let no_version = without("", "version");
    let others = [json!(0), json!(-1), json!(1.5), json!("1"), json!(null)]
        .map(|version| changed("/version", version));

    for manifest in [no_version].into_iter().chain(others) {
        assert_eq!(
            read_zine(&file_of(&manifest)).unwrap_err(),
            ReadZineError::Invalid,
            "{manifest}"
        );
    }
}

// 台紙のサイズ、オブジェクトの位置と大きさ、フォントサイズが、形式の決める範囲の整数でないファイルは、読み解けない。台紙の辺は1から16384、位置は整数、幅と高さとフォントサイズは1以上の整数である。
#[test]
fn file_with_a_number_out_of_its_range_is_refused() {
    for (pointer, value) in [
        ("/sheet/width", json!(0)),
        ("/sheet/width", json!(16385)),
        ("/sheet/height", json!(0)),
        ("/sheet/height", json!(16385)),
        ("/sheet/width", json!(1200.5)),
        ("/sheet/width", json!("1200")),
        ("/objects/0/x", json!(1.5)),
        ("/objects/0/y", json!(2147483648_i64)),
        ("/objects/1/x", json!("0")),
        ("/objects/1/y", json!(-2147483649_i64)),
        ("/objects/1/width", json!(0)),
        ("/objects/1/width", json!(-1)),
        ("/objects/1/height", json!(0)),
        ("/objects/1/font_size", json!(0)),
        ("/objects/1/font_size", json!(1.5)),
    ] {
        let manifest = changed(pointer, value);

        assert_invalid(&file_of(&manifest), &manifest.to_string());
    }
}

// 画像の中身が、赤、緑、青、不透明度が8ビットずつのPNGでないファイルは、読み解けない。JPEG、不透明度のないPNG、16ビットのPNG、途中で切れたPNGで確かめる。
#[test]
fn file_with_an_image_that_is_not_an_rgba_png_is_refused() {
    let jpeg = encoded(RgbImage::new(4, 3), ImageFormat::Jpeg);
    let rgb_png = encoded(RgbImage::new(4, 3), ImageFormat::Png);
    let deep_png = encoded(
        ImageBuffer::<Rgba<u16>, Vec<u16>>::new(4, 3),
        ImageFormat::Png,
    );
    let whole = rgba_png(4, 3);
    let truncated_png = whole[..whole.len() / 2].to_vec();

    for (case, image) in [
        ("jpeg", jpeg),
        ("rgb png", rgb_png),
        ("16 bit png", deep_png),
        ("truncated png", truncated_png),
    ] {
        assert_invalid(&file_with_image(image), case);
    }
}

// PNGの画素の数が、manifest.jsonの画像の幅と高さと違うファイルは、読み解けない。
#[test]
fn file_with_an_image_of_another_size_is_refused() {
    for (case, image) in [
        ("wider", rgba_png(5, 3)),
        ("taller", rgba_png(4, 4)),
        ("swapped", rgba_png(3, 4)),
    ] {
        assert_invalid(&file_with_image(image), case);
    }
}
