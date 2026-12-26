use std::{
    io::{Cursor, Read},
    path::PathBuf,
};

use image::{ColorType, ImageFormat, Rgb, RgbImage, RgbaImage};
use serde_json::{Value, json};
use sss_zine_core::{
    Effect, Event, ExportKind, FileEffect, Model, ObjectGeometry, ResizeHandle, ScreenEffect,
    SelectedEvent, TextSelectedEvent, Zoom,
};
use sss_zine_document::{
    BlendMode, FontSize, MAX_SAVE_FILE_SIZE, Object, ObjectId, Opacity, RgbColor, Sheet, SheetSize,
    read_zine,
};
use zip::{CompressionMethod, ZipArchive};

use super::images::{drop_at, file, model_with_sheet, png};
use super::support::encoded;

pub(super) fn models_in_every_selection_state() -> [Model; 3] {
    let nothing = model_with_sheet();
    let mut image = model_with_sheet();
    drop_at(&mut image, &png("sample.png", 20, 10), 500., 400.);
    let mut text = model_with_sheet();
    text.handle(Event::AddTextPressed);
    [nothing, image, text]
}

pub(super) fn save_to(model: &mut Model, path: &str) -> (PathBuf, Vec<u8>) {
    let effects = model.handle(Event::SavePathChosen(PathBuf::from(path)));
    let [Effect::Screen(ScreenEffect::DrawThumbnail { path, .. })] = &effects[..] else {
        panic!("missing the effect that draws the thumbnail: {effects:?}");
    };
    let mut effects = model.handle(Event::ThumbnailDrawn {
        path: path.clone(),
        png: None,
    });
    let Some(Effect::File(FileEffect::WriteSaveFile { path, bytes })) = effects.pop() else {
        panic!("missing the effect that writes the file");
    };
    assert_eq!(effects, []);
    (path, bytes)
}

pub(super) fn saved(model: &mut Model) -> Vec<u8> {
    save_to(model, "sample.zine").1
}

pub(super) fn entry(bytes: &[u8], name: &str) -> Vec<u8> {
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

pub(super) fn manifest(bytes: &[u8]) -> Value {
    serde_json::from_slice(&entry(bytes, "manifest.json")).unwrap()
}

pub(super) fn type_text(model: &mut Model, characters: &str) {
    let text = model
        .selected_object()
        .unwrap()
        .as_text()
        .unwrap()
        .text()
        .to_owned()
        + characters;
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::TextChanged(text));
}

pub(super) fn model_with_image_text_image() -> Model {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("folder/first.png", 200, 100), 500., 400.);
    model.handle(Event::AddTextPressed);
    type_text(&mut model, "こんにちは\nsample");
    drop_at(&mut model, &png("second.png", 64, 48), 10., 790.);
    model
}

#[derive(Debug, PartialEq)]
pub(super) enum Saved {
    Image {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        name: String,
        pixels: Vec<u8>,
    },
    Text {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        font_size: u32,
        text: String,
    },
}

pub(super) fn saved_values(sheet: &Sheet) -> Vec<Saved> {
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
            Object::Drawing(_) => unreachable!("these tests save no drawing"),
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

// 「保存」が押されると、モデルは、保存する場所を尋ねるエフェクトを返す。選択なし、画像を選択中、テキストを選択中のどの状態でも同じで、台紙も選択も変わらない。既定のファイル名は、ドロップした画像のある台紙ではその画像の名前で、ほかの台紙では決めない。
#[test]
fn pressing_save_returns_the_effect_that_asks_where_to_save() {
    let names = [None, Some("sample.zine".to_owned()), None];
    for (mut model, default_name) in models_in_every_selection_state().into_iter().zip(names) {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::SavePressed);

        assert_eq!(
            effects,
            [Effect::Screen(ScreenEffect::AskSavePath { default_name })],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// 保存する場所が選ばれると、モデルは、その場所にファイルの中身を書くエフェクトを返す。中身はzipで、中のmanifest.jsonに、形式の番号の1と、台紙のサイズと背景色がある。オブジェクトのない台紙では、オブジェクトの並びは空である。
#[test]
fn choosing_the_save_path_returns_the_effect_that_writes_the_file() {
    let mut model = model_with_sheet();

    let (path, bytes) = save_to(&mut model, "sample.zine");

    assert_eq!(path, PathBuf::from("sample.zine"));
    assert_eq!(
        manifest(&bytes),
        json!({
            "version": 1,
            "sheet": { "width": 1000, "height": 800, "background": "#ffffff" },
            "objects": []
        })
    );
}

// 保存の中身には、オブジェクトが、台紙の重ね順のまま、下から並ぶ。画像は、位置、大きさ、zipの中のPNGの名前、ファイル名を持つ。テキストは、位置、枠の大きさ、フォントサイズ、フォント、文字を持つ。どのオブジェクトも、不透明度と、表示するかを持つ。既定のフォントは、nullである。PNGの名前の番号は、画像だけを下から数えた順で、1から始まる。ファイル名に、フォルダーは入らない。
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
                "name": "first.png",
                "opacity": 100,
                "blend": "normal",
                "rotation": 0,
                "visible": true,
                "flip_horizontal": false,
                "flip_vertical": false
            },
            {
                "type": "text",
                "x": 300, "y": 350, "width": 400, "height": 100,
                "font_size": 32,
                "font_family": null,
                "color": "#000000",
                "bold": false,
                "italic": false,
                "align": "left",
                "shadow": false,
                "shadow_x": 5,
                "shadow_y": 5,
                "shadow_blur": 5,
                "shadow_color": "#999999",
                "letter_spacing": 0,
                "line_height": null,
                "writing_mode": "horizontal-tb",
                "text": "こんにちは\nsample",
                "opacity": 100,
                "blend": "normal",
                "rotation": 0,
                "visible": true,
                "flip_horizontal": false,
                "flip_vertical": false
            },
            {
                "type": "image",
                "x": -22, "y": 766, "width": 64, "height": 48,
                "file": "images/2.png",
                "name": "second.png",
                "opacity": 100,
                "blend": "normal",
                "rotation": 0,
                "visible": true,
                "flip_horizontal": false,
                "flip_vertical": false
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

    let read = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();

    let sheet = model.sheet().unwrap();
    assert_eq!(read.size(), sheet.size());
    assert_eq!(saved_values(&read), saved_values(sheet));
    assert_eq!(saved_values(&read).len(), 3);
    let first = read.objects()[0].as_image().unwrap();
    assert_eq!(first.path(), PathBuf::from("first.png"));
    let ids: Vec<_> = read.objects().iter().map(Object::id).collect();
    assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2]);
}

// 文字のないテキストも、保存して読み解くと、文字のないテキストに戻る。位置、枠の大きさ、フォントサイズは、保存したときと同じである。
#[test]
fn empty_text_is_read_back_as_an_empty_text() {
    let mut model = model_with_sheet();
    model.handle(Event::AddTextPressed);
    let bytes = saved(&mut model);

    let read = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(saved_values(&read), saved_values(model.sheet().unwrap()));
    assert_eq!(read.objects().len(), 1);
    assert_eq!(read.objects()[0].as_text().unwrap().text(), "");
}

// JPEGからできた画像は、PNGとして保存される。読み解くと、画素は、保存したときと同じである。ファイル名は、元のJPEGの名前のままである。
#[test]
fn image_from_a_jpeg_is_saved_as_png_and_read_back_with_the_same_pixels() {
    let picture = RgbImage::from_fn(8, 6, |x, y| Rgb([(x * 30) as u8, (y * 40) as u8, 200]));
    let jpeg = file("folder/sample.jpg", &encoded(picture, ImageFormat::Jpeg));
    let mut model = model_with_sheet();
    drop_at(&mut model, &jpeg, 500., 400.);
    let bytes = saved(&mut model);

    let read = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();

    let png = entry(&bytes, "images/1.png");
    assert_eq!(image::guess_format(&png).unwrap(), ImageFormat::Png);
    let before = model.sheet().unwrap().objects()[0].as_image().unwrap();
    let after = read.objects()[0].as_image().unwrap();
    assert_eq!((after.width(), after.height()), (8., 6.));
    assert_eq!(after.pixels(), before.pixels());
    assert!(
        after
            .pixels()
            .chunks(4)
            .any(|pixel| pixel[..3] != [0, 0, 0])
    );
    assert_eq!(after.file_name(), "sample.jpg");
}

// 保存する場所が選ばれたとき、選択なし、画像を選択中、テキストを選択中のどの状態でも、ファイルを書くエフェクトが返り、台紙も選択も変わらない。保存の中身を読み解くと、その台紙である。
#[test]
fn choosing_the_save_path_changes_nothing_in_every_selection_state() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let (path, bytes) = save_to(&mut model, "sample.zine");

        assert_eq!(path, PathBuf::from("sample.zine"), "{selection:?}");
        assert_eq!(model.sheet().cloned(), sheet, "{selection:?}");
        assert_eq!(model.selection(), selection);
        assert!(!model.has_save_failed());
        let read = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();
        assert_eq!(saved_values(&read), saved_values(sheet.as_ref().unwrap()));
    }
}

// 同じ台紙を2回保存すると、同じ中身ができる。
#[test]
fn same_sheet_always_gives_the_same_bytes() {
    let mut model = model_with_image_text_image();

    let first = saved(&mut model);
    let second = saved(&mut model);

    assert_eq!(first, second);
}

pub(super) fn written(model: &mut Model, succeeded: bool) -> Vec<Effect> {
    save_to(model, "sample.zine");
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

pub(super) type Operation = fn(&mut Model);
pub(super) type Start = fn() -> Model;

pub(super) fn model_with_image_and_selected_text() -> Model {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    model.handle(Event::AddTextPressed);
    type_text(&mut model, "sample");
    model
}

pub(super) fn model_with_selected_empty_text() -> Model {
    let mut model = model_with_sheet();
    model.handle(Event::AddTextPressed);
    model
}

fn object_id(model: &Model, index: usize) -> ObjectId {
    model.sheet().unwrap().objects()[index].id()
}

fn to_text(model: &mut Model, event: TextSelectedEvent) {
    model.selected_text_mut().unwrap().handle(event);
}

pub(super) fn operations_of_the_artist() -> Vec<(&'static str, Operation)> {
    vec![
        ("open", |model| {
            model.handle(Event::OpenPressed);
        }),
        ("save", |model| {
            model.handle(Event::SavePressed);
        }),
        ("export", |model| {
            model.handle(Event::ExportPressed(ExportKind::Png));
        }),
        ("sheet size", |model| {
            model.handle(Event::SheetSizeChanged(SheetSize::new(300, 200).unwrap()));
        }),
        ("background color", |model| {
            model.handle(Event::BackgroundColorChosen(RgbColor::new(0, 0, 128)));
        }),
        ("add text", |model| {
            model.handle(Event::AddTextPressed);
        }),
        ("drop one image", |model| {
            drop_at(model, &png("second.png", 20, 10), 500., 400.);
        }),
        ("click another object", |model| {
            let image = object_id(model, 0);
            model.handle(Event::ObjectClicked(image));
        }),
        ("delete with the key", |model| {
            let text = object_id(model, 1);
            model.handle(Event::ObjectClicked(text));
            model.handle(Event::DeletePressed);
        }),
        ("reorder", |model| {
            let (image, text) = (object_id(model, 0), object_id(model, 1));
            model.handle(Event::ObjectReordered {
                id: image,
                to: text,
            });
        }),
        ("drag", |model| {
            model
                .selected_mut()
                .unwrap()
                .handle(SelectedEvent::Dragged { x: 1., y: 2. });
        }),
        ("deselect", |model| {
            model
                .selected_mut()
                .unwrap()
                .handle(SelectedEvent::DeselectPressed);
        }),
        ("resize", |model| {
            let fixed = model
                .selected_object()
                .unwrap()
                .fixed_point(ResizeHandle::Right);
            to_text(
                model,
                TextSelectedEvent::Resized {
                    handle: ResizeHandle::Right,
                    x: 900.,
                    y: 0.,
                    fixed,
                },
            );
        }),
        ("font size", |model| {
            to_text(
                model,
                TextSelectedEvent::FontSizeChanged(FontSize::parse("48").unwrap()),
            );
        }),
        ("font family", |model| {
            to_text(
                model,
                TextSelectedEvent::FontFamilyChanged(Some("Sample Serif".to_owned())),
            );
        }),
        ("change the text", |model| {
            to_text(model, TextSelectedEvent::TextChanged("a".to_owned()));
        }),
        ("opacity", |model| {
            model
                .selected_mut()
                .unwrap()
                .handle(SelectedEvent::OpacityChanged(Opacity::parse("50").unwrap()));
        }),
        ("blend mode", |model| {
            model
                .selected_mut()
                .unwrap()
                .handle(SelectedEvent::BlendChanged(BlendMode::Screen));
        }),
        ("duplicate", |model| {
            model.handle(Event::DuplicatePressed { random: 5 });
        }),
        ("hide an object", |model| {
            let id = object_id(model, 0);
            model.handle(Event::VisibilityChanged { id, visible: false });
        }),
    ]
}

// 保存の失敗は、描き手の次の操作で消える。操作とは、「開く」を押す、「保存」を押す、書き出しの種類を選ぶ、テキストを追加する、背景色を変える、台紙のサイズを変える、画像のファイルを1つドロップして画像が追加される、パネルで別のオブジェクトをクリックする、重ね順を変える、オブジェクトをドラッグで動かす、選択解除ボタンを押す、テキストオブジェクトをハンドルでリサイズする、フォントサイズを変える、フォントを変える、テキストオブジェクトの文字を変える、オブジェクトの不透明度を変える、オブジェクトの合成方法を変える、オブジェクトを複製する、オブジェクトを非表示にする、である。
#[test]
fn failed_save_is_forgotten_at_the_next_operation_of_the_artist() {
    for (name, operate) in operations_of_the_artist() {
        let mut model = model_with_image_and_selected_text();
        written(&mut model, false);

        operate(&mut model);

        assert!(!model.has_save_failed(), "{name}");
    }
}

pub(super) fn operations_that_do_nothing() -> Vec<(&'static str, Start, Operation)> {
    vec![
        (
            "drop several files",
            model_with_image_and_selected_text,
            |model| {
                model.handle(Event::FilesDropped {
                    paths: vec![PathBuf::from("first.png"), PathBuf::from("second.png")],
                    at: None,
                });
            },
        ),
        (
            "click the selected object",
            model_with_image_and_selected_text,
            |model| {
                let text = object_id(model, 1);
                model.handle(Event::ObjectClicked(text));
            },
        ),
        (
            "press the delete key while the caret shows",
            model_with_image_and_selected_text,
            |model| {
                model.handle(Event::DeletePressed);
            },
        ),
        (
            "press the selected text",
            model_with_image_and_selected_text,
            |model| {
                to_text(model, TextSelectedEvent::Pressed);
            },
        ),
        (
            "reorder to the same place",
            model_with_image_and_selected_text,
            |model| {
                let image = object_id(model, 0);
                model.handle(Event::ObjectReordered {
                    id: image,
                    to: image,
                });
            },
        ),
        (
            "change an empty text to nothing",
            model_with_selected_empty_text,
            |model| {
                to_text(model, TextSelectedEvent::TextChanged(String::new()));
            },
        ),
        (
            "choose the current font",
            model_with_image_and_selected_text,
            |model| {
                to_text(model, TextSelectedEvent::FontFamilyChanged(None));
            },
        ),
        ("cancel", model_with_image_and_selected_text, |model| {
            model.handle(Event::SaveCancelled);
        }),
        ("cancel open", model_with_image_and_selected_text, |model| {
            model.handle(Event::OpenCancelled);
        }),
        (
            "cancel export",
            model_with_image_and_selected_text,
            |model| {
                model.handle(Event::ExportCancelled);
            },
        ),
    ]
}

// 保存の失敗は、何もしないと決めた操作では消えない。複数のファイルのドロップ、選択されているオブジェクトのクリック、元と同じ位置への並べ替え、文字のないテキストを空にする文字の変更、テキストオブジェクトの今のフォントの選択である。保存のダイアログの取り消しでも、開くダイアログの取り消しでも、書き出しのダイアログの取り消しでも消えない。
#[test]
fn failed_save_stays_at_an_operation_that_does_nothing() {
    for (name, start, operate) in operations_that_do_nothing() {
        let mut model = start();
        written(&mut model, false);

        operate(&mut model);

        assert!(model.has_save_failed(), "{name}");
    }
}

// 保存の失敗は、画像でないファイルを1つドロップしても消えない。画像が追加されないからである。画像でない中身が届いたときと、ファイルを読めなかったときである。
#[test]
fn failed_save_stays_when_the_dropped_file_adds_no_image() {
    for bytes in [Some(b"sample".to_vec()), None] {
        let mut model = model_with_image_and_selected_text();
        written(&mut model, false);
        let path = PathBuf::from("sample.txt");

        model.handle(Event::FilesDropped {
            paths: vec![path.clone()],
            at: None,
        });
        assert!(model.has_save_failed(), "{bytes:?}");
        model.handle(Event::FileRead {
            path,
            at: None,
            bytes: bytes.clone(),
        });

        assert!(model.has_save_failed(), "{bytes:?}");
    }
}

// 保存の失敗は、表示領域の大きさが変わっても消えない。描き手の操作ではないからである。
#[test]
fn failed_save_stays_when_the_view_is_resized() {
    let mut model = model_with_image_and_selected_text();
    written(&mut model, false);

    model.handle(Event::ViewResized {
        width: 800.,
        height: 600.,
    });

    assert!(model.has_save_failed());
}

// 保存の失敗は、倍率を変えても消えない。倍率を変えるイベントは、エフェクトを返さない。
#[test]
fn failed_save_stays_when_the_scale_is_changed() {
    let mut model = model_with_image_and_selected_text();
    model.handle(Event::ViewResized {
        width: 800.,
        height: 600.,
    });
    written(&mut model, false);

    let effects = model.handle(Event::Zoomed {
        zoom: Zoom::In,
        anchor: None,
    });

    assert_eq!(effects, []);
    assert!(model.has_save_failed());
}

// 倍率を変えても、保存の中身は変わらない。
#[test]
fn saved_bytes_do_not_change_with_the_scale() {
    let mut model = model_with_image_and_selected_text();
    model.handle(Event::ViewResized {
        width: 800.,
        height: 600.,
    });
    let before = saved(&mut model);

    model.handle(Event::Zoomed {
        zoom: Zoom::In,
        anchor: None,
    });

    assert_eq!(saved(&mut model), before);
}

// 失敗の後で「保存」を押し、もう一度書けなかったときは、モデルは、また失敗を覚える。
#[test]
fn second_failed_save_is_kept_again() {
    let mut model = model_with_image_and_selected_text();
    written(&mut model, false);
    model.handle(Event::SavePressed);
    save_to(&mut model, "sample.zine");

    written(&mut model, false);

    assert!(model.has_save_failed());
}

// 台紙が作られる前に「保存」が押されたイベントが届くと、panicする。
#[test]
#[should_panic]
fn save_pressed_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::SavePressed);
}

// 台紙が作られる前に保存する場所が選ばれたイベントが届くと、panicする。
#[test]
#[should_panic]
fn save_path_chosen_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::SavePathChosen(PathBuf::from("sample.zine")));
}

// 台紙が作られる前に保存のダイアログが取り消されたイベントが届くと、panicする。
#[test]
#[should_panic]
fn save_cancelled_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::SaveCancelled);
}

// 台紙が作られる前に保存のファイルを書いた結果が届くと、panicする。
#[test]
#[should_panic]
fn save_file_written_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::SaveFileWritten {
        path: PathBuf::from("sample.zine"),
        succeeded: false,
    });
}
