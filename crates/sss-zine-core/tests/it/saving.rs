use std::{
    io::{Cursor, Read},
    path::PathBuf,
};

use image::{ColorType, ImageFormat, RgbaImage};
use serde_json::{Value, json};
use sss_zine_core::{
    Effect, Event, FileEffect, Model, Object, ScreenEffect, Sheet, TextSelectedEvent, read_zine,
};
use zip::{CompressionMethod, ZipArchive};

use super::images::{drop_at, encoded, file, model_with_sheet, png};

fn models_in_every_selection_state() -> [Model; 3] {
    let nothing = model_with_sheet();
    let mut image = model_with_sheet();
    drop_at(&mut image, &png("sample.png", 20, 10), 500., 400.);
    let mut text = model_with_sheet();
    text.handle(Event::AddTextPressed);
    [nothing, image, text]
}

fn save_to(model: &mut Model, path: &str) -> (PathBuf, Vec<u8>) {
    let mut effects = model.handle(Event::SavePathChosen(PathBuf::from(path)));
    let Some(Effect::File(FileEffect::WriteSaveFile { path, bytes })) = effects.pop() else {
        panic!("missing the effect that writes the file");
    };
    assert_eq!(effects, []);
    (path, bytes)
}

fn saved(model: &mut Model) -> Vec<u8> {
    save_to(model, "sample.zine").1
}

fn entry(bytes: &[u8], name: &str) -> Vec<u8> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut content = Vec::new();
    archive
        .by_name(name)
        .unwrap()
        .read_to_end(&mut content)
        .unwrap();
    content
}

fn entry_names(bytes: &[u8]) -> Vec<String> {
    let archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut names: Vec<String> = archive
        .file_names()
        .map(|name| name.unwrap().into_owned())
        .collect();
    names.sort();
    names
}

fn compression(bytes: &[u8], name: &str) -> CompressionMethod {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
    archive.by_name(name).unwrap().compression()
}

fn manifest(bytes: &[u8]) -> Value {
    serde_json::from_slice(&entry(bytes, "manifest.json")).unwrap()
}

fn type_text(model: &mut Model, characters: &str) {
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CharactersTyped(characters.to_owned()));
}

fn model_with_image_text_image() -> Model {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("folder/first.png", 200, 100), 500., 400.);
    model.handle(Event::AddTextPressed);
    type_text(&mut model, "こんにちは\nsample");
    drop_at(&mut model, &png("second.png", 64, 48), 10., 790.);
    model
}

#[derive(Debug, PartialEq)]
enum Saved {
    Image {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        name: String,
        pixels: Vec<u8>,
    },
    Text {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        font_size: u32,
        text: String,
    },
}

fn saved_values(sheet: &Sheet) -> Vec<Saved> {
    sheet
        .objects()
        .iter()
        .map(|object| match object {
            Object::Image(image) => Saved::Image {
                x: image.x(),
                y: image.y(),
                width: image.width(),
                height: image.height(),
                name: image.file_name(),
                pixels: image.pixels().to_vec(),
            },
            Object::Text(text) => Saved::Text {
                x: text.x(),
                y: text.y(),
                width: text.width(),
                height: text.height(),
                font_size: text.font_size(),
                text: text.text().to_owned(),
            },
        })
        .collect()
}

fn translucent_png(name: &str) -> super::images::ImageFile {
    let pixels = [
        255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 10, 20, 30, 255,
    ];
    let image = RgbaImage::from_raw(2, 2, pixels.to_vec()).unwrap();
    file(name, &encoded(image, ImageFormat::Png))
}

// 「保存」が押されると、モデルは、保存する場所を尋ねるエフェクトを返す。既定のファイル名は「無題.zine」である。選択なし、画像を選択中、テキストを選択中のどの状態でも同じで、台紙も選択も変わらない。
#[test]
fn pressing_save_returns_the_effect_that_asks_where_to_save() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::SavePressed);

        assert_eq!(
            effects,
            [Effect::Screen(ScreenEffect::AskSavePath {
                default_name: "無題.zine".to_owned()
            })],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// 保存する場所が選ばれると、モデルは、その場所にファイルの中身を書くエフェクトを返す。中身はzipで、中のmanifest.jsonに、形式の番号の1と、台紙のサイズがある。オブジェクトのない台紙では、オブジェクトの並びは空である。
#[test]
fn choosing_the_save_path_returns_the_effect_that_writes_the_file() {
    let mut model = model_with_sheet();

    let (path, bytes) = save_to(&mut model, "sample.zine");

    assert_eq!(path, PathBuf::from("sample.zine"));
    assert_eq!(
        manifest(&bytes),
        json!({
            "version": 1,
            "sheet": { "width": 1000, "height": 800 },
            "objects": []
        })
    );
}

// 保存の中身には、オブジェクトが、台紙の重ね順のまま、下から並ぶ。画像は、位置、大きさ、zipの中のPNGの名前、ファイル名を持つ。テキストは、位置、枠の大きさ、フォントサイズ、文字を持つ。PNGの名前の番号は、画像だけを下から数えた順で、1から始まる。ファイル名に、フォルダーは入らない。
#[test]
fn saved_manifest_lists_the_objects_from_the_bottom() {
    let mut model = model_with_image_text_image();

    let bytes = saved(&mut model);

    assert_eq!(
        manifest(&bytes)["objects"],
        json!([
            {
                "type": "image",
                "x": 400, "y": 350, "width": 200, "height": 100,
                "file": "images/1.png",
                "name": "first.png"
            },
            {
                "type": "text",
                "x": 300, "y": 350, "width": 400, "height": 100,
                "font_size": 32,
                "text": "こんにちは\nsample"
            },
            {
                "type": "image",
                "x": -22, "y": 766, "width": 64, "height": 48,
                "file": "images/2.png",
                "name": "second.png"
            }
        ])
    );
}

// 画像1つにつき、PNGのファイルが1つ、zipのimages/に入る。PNGは、赤、緑、青、不透明度が8ビットずつの形式で、デコードすると、画像の画素と同じである。同じファイルを2回ドロップしても、PNGは2つ入る。
#[test]
fn saved_file_holds_one_png_of_the_pixels_for_each_image() {
    let pixels = [
        255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 10, 20, 30, 255,
    ];
    let image = RgbaImage::from_raw(2, 2, pixels.to_vec()).unwrap();
    let file = file("sample.png", &encoded(image, ImageFormat::Png));
    let mut model = model_with_sheet();
    drop_at(&mut model, &file, 500., 400.);
    drop_at(&mut model, &file, 500., 400.);

    let bytes = saved(&mut model);

    assert_eq!(
        entry_names(&bytes),
        ["images/1.png", "images/2.png", "manifest.json"]
    );
    for name in ["images/1.png", "images/2.png"] {
        let entry = entry(&bytes, name);
        assert_eq!(image::guess_format(&entry).unwrap(), ImageFormat::Png);
        let decoded = image::load_from_memory(&entry).unwrap();
        assert_eq!(decoded.color(), ColorType::Rgba8, "{name}");
        assert_eq!((decoded.width(), decoded.height()), (2, 2), "{name}");
        assert_eq!(decoded.into_bytes(), pixels, "{name}");
    }
}

// PNGのファイルは、zipの中で圧縮されない。manifest.jsonは、圧縮される。
#[test]
fn saved_png_is_stored_and_the_manifest_is_deflated() {
    let mut model = model_with_image_text_image();

    let bytes = saved(&mut model);

    assert_eq!(
        compression(&bytes, "images/1.png"),
        CompressionMethod::Stored
    );
    assert_eq!(
        compression(&bytes, "manifest.json"),
        CompressionMethod::Deflated
    );
}

// 選ばれた場所の拡張子が`.zine`でないときは、末尾に`.zine`が足される。`.zine`のときは、そのままである。大文字と小文字は区別しない。
#[test]
fn chosen_path_without_the_zine_extension_gets_it() {
    for (chosen, written) in [
        ("sample", "sample.zine"),
        ("sample.txt", "sample.txt.zine"),
        ("sample.zinex", "sample.zinex.zine"),
        ("folder/sample", "folder/sample.zine"),
        ("sample.zine", "sample.zine"),
        ("sample.ZINE", "sample.ZINE"),
        ("folder.zine/sample", "folder.zine/sample.zine"),
    ] {
        let mut model = model_with_sheet();

        let (path, _) = save_to(&mut model, chosen);

        assert_eq!(path, PathBuf::from(written), "{chosen}");
    }
}

// 保存した中身を読み解くと、台紙のサイズ、オブジェクトの値、重ね順が、保存したときと同じである。画像の画素も同じである。画像のファイルの場所は、フォルダーのない、ファイル名だけになる。オブジェクトのIDは、どれも違う。
#[test]
fn saved_sheet_is_read_back_as_it_was() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &translucent_png("folder/first.png"), 500., 400.);
    model.handle(Event::AddTextPressed);
    type_text(&mut model, "こんにちは\nsample");
    drop_at(&mut model, &png("second.png", 64, 48), 10., 790.);
    let bytes = saved(&mut model);

    let read = read_zine(&bytes).unwrap();

    let sheet = model.sheet().unwrap();
    assert_eq!(read.size(), sheet.size());
    assert_eq!(saved_values(&read), saved_values(sheet));
    assert_eq!(saved_values(&read).len(), 3);
    let first = read.objects()[0].as_image().unwrap();
    assert_eq!(first.path(), PathBuf::from("first.png"));
    let ids: Vec<_> = read.objects().iter().map(Object::id).collect();
    assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2]);
}

// 同じ台紙を2回保存すると、同じ中身ができる。
#[test]
fn same_sheet_always_gives_the_same_bytes() {
    let mut model = model_with_image_text_image();

    let first = saved(&mut model);
    let second = saved(&mut model);

    assert_eq!(first, second);
}

fn written(model: &mut Model, succeeded: bool) -> Vec<Effect> {
    model.handle(Event::SaveFileWritten {
        path: PathBuf::from("sample.zine"),
        succeeded,
    })
}

// 保存のダイアログが取り消されても、台紙も、選択も、保存の失敗の印も変わらず、エフェクトも返らない。どの選択の状態でも同じである。
#[test]
fn cancelling_the_save_dialog_changes_nothing() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::SaveCancelled);

        assert_eq!(effects, [], "{selection:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
        assert!(!model.has_save_failed());
    }
}

// 保存のファイルを書けなかったことが届くと、モデルは、保存の失敗を覚える。エフェクトは返らない。どの選択の状態でも同じである。台紙を作った直後は、失敗を覚えていない。
#[test]
fn failed_write_of_the_save_file_is_kept_in_the_model() {
    for mut model in models_in_every_selection_state() {
        assert!(!model.has_save_failed());

        let effects = written(&mut model, false);

        assert_eq!(effects, []);
        assert!(model.has_save_failed());
    }
}

// 保存のファイルを書けたことが届いても、何も変わらず、エフェクトも返らない。
#[test]
fn successful_write_of_the_save_file_changes_nothing() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = written(&mut model, true);

        assert_eq!(effects, [], "{selection:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
        assert!(!model.has_save_failed());
    }
}
