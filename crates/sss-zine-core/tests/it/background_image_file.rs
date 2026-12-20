use std::{io::Cursor, path::PathBuf};

use image::{ImageFormat, Rgba, RgbaImage};
use serde_json::{Value, json};
use sss_zine_core::{BackgroundImageChoice, Event, Model};
use sss_zine_document::{BackgroundPlacement, MAX_SAVE_FILE_SIZE, ReadZineError, Sheet, read_zine};
use zip::ZipArchive;

use super::images::{encoded, model_with_sheet};
use super::reading::zip_of;
use super::saving::{entry, manifest, saved};

const BACKGROUND_FILE: &str = "images/background.png";

fn pixels_png(width: u32, height: u32) -> Vec<u8> {
    let mut image = RgbaImage::new(width, height);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = Rgba([x as u8, y as u8, 7, 200]);
    }
    encoded(image, ImageFormat::Png)
}

fn model_with_background(choice: BackgroundImageChoice) -> Model {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);
    model.handle(Event::BackgroundImagePathChosen(PathBuf::from(
        "sample.png",
    )));
    model.handle(Event::BackgroundImageRead {
        path: PathBuf::from("C:/pictures/sample.png"),
        bytes: Some(pixels_png(30, 20)),
    });
    model.handle(Event::BackgroundImagePlaced(choice));
    model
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

// 背景画像は、保存のファイルの`sheet`の`background_image`に、ファイルの名前と、元のファイル名と、置き方で書かれる。形式の番号は1のままである。
#[test]
fn background_image_is_saved_in_the_sheet() {
    let mut model = model_with_background(BackgroundImageChoice::Fit);

    let bytes = saved(&mut model);

    let manifest = manifest(&bytes);
    assert_eq!(
        manifest["sheet"]["background_image"],
        json!({ "file": BACKGROUND_FILE, "name": "sample.png", "placement": "fit" })
    );
    assert_eq!(manifest["version"], 1);
}

// 等倍の背景画像の置き方は、`actual`と書かれる。台紙のサイズを画像に合わせたときも、同じである。
#[test]
fn actual_placement_is_saved_as_actual() {
    for choice in [
        BackgroundImageChoice::Actual,
        BackgroundImageChoice::SheetToImage,
    ] {
        let mut model = model_with_background(choice);

        let bytes = saved(&mut model);

        assert_eq!(
            manifest(&bytes)["sheet"]["background_image"]["placement"],
            "actual"
        );
    }
}

// 背景画像の画素は、PNGとして`images/background.png`に入り、zipの中では圧縮されない。画像のオブジェクトの番号の決まりに入らない。
#[test]
fn background_image_pixels_are_saved_as_an_uncompressed_png() {
    let mut model = model_with_background(BackgroundImageChoice::Actual);

    let bytes = saved(&mut model);

    let png = image::load_from_memory(&entry(&bytes, BACKGROUND_FILE))
        .unwrap()
        .into_rgba8();
    assert_eq!(
        png,
        image::load_from_memory(&pixels_png(30, 20))
            .unwrap()
            .into_rgba8()
    );
    let mut archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    assert_eq!(
        archive.by_name(BACKGROUND_FILE).unwrap().compression(),
        zip::CompressionMethod::Stored
    );
}

// 背景画像がない台紙を保存すると、`background_image`の項目も、PNGのファイルもない。
#[test]
fn sheet_without_a_background_image_saves_neither_entry_nor_file() {
    let mut model = model_with_sheet();

    let bytes = saved(&mut model);

    assert!(manifest(&bytes)["sheet"].get("background_image").is_none());
    let archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    assert!(
        archive
            .file_names()
            .all(|name| name.unwrap() != BACKGROUND_FILE)
    );
}

// 保存した背景画像を読み解くと、画素と、ファイル名と、置き方が同じに戻る。ファイル名は、フォルダーを除いたものである。
#[test]
fn saved_background_image_is_read_back() {
    let mut model = model_with_background(BackgroundImageChoice::Fit);
    let before = model.sheet().unwrap().background_image().unwrap().clone();

    let sheet = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let image = sheet.background_image().unwrap();
    assert_eq!(image.file_name(), "sample.png");
    assert_eq!(image.placement(), BackgroundPlacement::Fit);
    assert_eq!((image.pixel_width(), image.pixel_height()), (30, 20));
    assert_eq!(image.pixels(), before.pixels());
    assert_eq!(image.frame(sheet.size()), before.frame(sheet.size()));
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

// 保存のファイルを開くと、台紙の背景画像は、ファイルの背景画像に置き換わる。ファイルに背景画像がなければ、なくなる。
#[test]
fn opening_a_file_replaces_the_background_image() {
    let mut source = model_with_background(BackgroundImageChoice::Fit);
    let with_image = saved(&mut source);
    let without_image = saved(&mut model_with_sheet());
    let mut model = model_with_sheet();
    let open = |model: &mut Model, bytes: &[u8]| {
        model.handle(Event::SaveFileRead {
            path: PathBuf::from("sample.zine"),
            bytes: Some(bytes.to_vec()),
        });
    };

    open(&mut model, &with_image);
    assert!(model.sheet().unwrap().background_image().is_some());
    open(&mut model, &without_image);
    assert!(model.sheet().unwrap().background_image().is_none());
}
