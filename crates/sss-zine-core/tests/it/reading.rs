use std::io::{Cursor, Write};

use image::{ImageFormat, RgbImage, RgbaImage};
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
