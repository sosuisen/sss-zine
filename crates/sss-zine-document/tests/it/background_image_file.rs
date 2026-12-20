use image::{ImageFormat, Rgba, RgbaImage};
use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, Sheet, read_zine};

use super::reading::zip_of;
use super::support::encoded;

const BACKGROUND_FILE: &str = "images/background.png";

fn pixels_png(width: u32, height: u32) -> Vec<u8> {
    let mut image = RgbaImage::new(width, height);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = Rgba([x as u8, y as u8, 7, 200]);
    }
    encoded(image, ImageFormat::Png)
}

fn file_with(background_image: &Value, entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 640, "height": 480, "background_image": background_image },
        "objects": []
    });
    let mut all = vec![("manifest.json", manifest.to_string().into_bytes())];
    all.extend(entries.iter().cloned());
    zip_of(&all)
}

fn sheet_of(background_image: &Value, png: Vec<u8>) -> Result<Sheet, ReadZineError> {
    read_zine(
        &file_with(background_image, &[(BACKGROUND_FILE, png)]),
        MAX_SAVE_FILE_SIZE,
    )
}

fn entry_of(placement: &str) -> Value {
    json!({ "file": BACKGROUND_FILE, "name": "sample.png", "placement": placement })
}

// `name`にフォルダーがあっても、読み解いたファイル名はフォルダーを除いたものになる。
#[test]
fn folder_of_the_name_is_dropped() {
    let entry =
        json!({ "file": BACKGROUND_FILE, "name": "a/b\\sample.png", "placement": "actual" });

    let sheet = sheet_of(&entry, pixels_png(4, 3)).unwrap();

    assert_eq!(sheet.background_image().unwrap().file_name(), "sample.png");
}

// 背景画像は、`file`の値のとおりのzipの中の名前から読む。
#[test]
fn background_image_is_read_from_the_file_of_the_entry() {
    let entry = json!({ "file": "other/bg.png", "name": "sample.png", "placement": "actual" });
    let file = file_with(&entry, &[("other/bg.png", pixels_png(4, 3))]);

    let sheet = read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(sheet.background_image().unwrap().pixel_width(), 4);
}

// 背景画像の項目がない、またはnullの保存のファイルは、背景画像のない台紙として開く。
#[test]
fn file_without_a_background_image_has_none() {
    for sheet in [
        json!({ "width": 640, "height": 480 }),
        json!({ "width": 640, "height": 480, "background_image": null }),
    ] {
        let manifest = json!({ "version": 1, "sheet": sheet, "objects": [] });
        let file = zip_of(&[("manifest.json", manifest.to_string().into_bytes())]);

        let sheet = read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap();

        assert!(sheet.background_image().is_none());
    }
}

// 置き方が`actual`と`fit`のどちらでもない背景画像は、保存のファイルではない。
#[test]
fn unknown_placement_is_invalid() {
    for placement in ["stretch", "Fit", ""] {
        assert_eq!(
            sheet_of(&entry_of(placement), pixels_png(4, 3)).err(),
            Some(ReadZineError::Invalid),
            "{placement}"
        );
    }
}

// `background_image`の項目が形式に合わないとき、保存のファイルではない。項目の型が違うとき、`file`か`name`か`placement`がないとき、`name`が文字列でないときである。
#[test]
fn broken_background_image_entry_is_invalid() {
    let mut without = Vec::new();
    for key in ["file", "name", "placement"] {
        let mut entry = entry_of("fit");
        entry.as_object_mut().unwrap().remove(key);
        without.push(entry);
    }
    let mut number_name = entry_of("fit");
    number_name["name"] = json!(3);

    for entry in without
        .into_iter()
        .chain([json!(3), json!([]), number_name])
    {
        assert_eq!(
            sheet_of(&entry, pixels_png(4, 3)).err(),
            Some(ReadZineError::Invalid),
            "{entry}"
        );
    }
}

// `file`の名前のファイルがzipの中にないとき、またはPNGでないとき、保存のファイルではない。
#[test]
fn missing_or_broken_background_file_is_invalid() {
    let entry = entry_of("fit");
    let missing = file_with(&entry, &[]);
    assert_eq!(
        read_zine(&missing, MAX_SAVE_FILE_SIZE).err(),
        Some(ReadZineError::Invalid)
    );

    assert_eq!(
        sheet_of(&entry, b"not a png".to_vec()).err(),
        Some(ReadZineError::Invalid)
    );
}

// 背景画像の画素を展開した大きさも、読んでよい大きさの上限に数える。超えると、開けない。
#[test]
fn background_image_counts_toward_the_size_limit() {
    let file = file_with(&entry_of("fit"), &[(BACKGROUND_FILE, pixels_png(100, 100))]);

    assert_eq!(
        read_zine(&file, 10_000).err(),
        Some(ReadZineError::TooLarge)
    );
}
