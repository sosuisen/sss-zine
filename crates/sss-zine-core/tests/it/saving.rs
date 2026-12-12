use std::{
    io::{Cursor, Read},
    path::PathBuf,
};

use serde_json::{Value, json};
use sss_zine_core::{Effect, Event, FileEffect, Model, ScreenEffect};
use zip::ZipArchive;

use super::images::{drop_at, model_with_sheet, png};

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

fn manifest(bytes: &[u8]) -> Value {
    serde_json::from_slice(&entry(bytes, "manifest.json")).unwrap()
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
