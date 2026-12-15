use drawing_function_api::{ChoiceItem, FieldType, UsageInfo};
use serde_json::json;
use std::path::PathBuf;

use sss_zine_core::{DrawingObject, Event, Model};

use super::drawing::{choose_star, drawing, drawings_of, field, model_with_functions, svg};
use super::saving::{entry, manifest, saved};

fn every_type_usage() -> UsageInfo {
    UsageInfo {
        plugin_version: 3,
        fields: vec![
            field(
                "points",
                FieldType::Integer {
                    min: 3,
                    max: 20,
                    default: 5,
                },
            ),
            field(
                "inner",
                FieldType::Float {
                    min: 0.1,
                    max: 0.9,
                    default: 0.4,
                },
            ),
            field(
                "corner",
                FieldType::Choice {
                    items: vec![ChoiceItem {
                        value: "sharp".to_owned(),
                        label: "とがる".to_owned(),
                    }],
                    default: "sharp".to_owned(),
                },
            ),
            field(
                "fill",
                FieldType::Color {
                    default: "FFD700FF".to_owned(),
                },
            ),
            field("seed", FieldType::Seed { default: None }),
        ],
    }
}

pub(super) fn model_with_a_drawing() -> (Model, DrawingObject) {
    let mut model = model_with_functions();
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Ok(every_type_usage())));
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));
    let added = drawings_of(&model).pop().unwrap();
    (model, added)
}

// 保存の中身には、描画オブジェクトが、位置、枠の大きさ、プラグインの場所、プラグインバージョン、引数の並び、zipの中のSVGの名前を持って並ぶ。引数は、名前と型と値を持つ。SVGは、`drawings/`の下に、描画オブジェクトだけを下から数えた番号で入る。
#[test]
fn saved_manifest_has_the_drawing_and_its_svg() {
    let (mut model, _) = model_with_a_drawing();

    let bytes = saved(&mut model);

    assert_eq!(
        manifest(&bytes)["objects"],
        json!([{
            "type": "drawing",
            "x": 400, "y": 350, "width": 200, "height": 100,
            "plugin": "shapes/star.wasm",
            "plugin_version": 3,
            "arguments": [
                { "name": "points", "type": "integer", "value": 5 },
                { "name": "inner", "type": "float", "value": 0.4 },
                { "name": "corner", "type": "choice", "value": "sharp" },
                { "name": "fill", "type": "color", "value": "FFD700FF" },
                { "name": "seed", "type": "seed", "value": 7 }
            ],
            "file": "drawings/1.svg"
        }])
    );
    assert_eq!(entry(&bytes, "drawings/1.svg"), svg(200, 100).into_bytes());
}

pub(super) fn open(model: &mut Model, bytes: Vec<u8>) -> Vec<sss_zine_core::Effect> {
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(bytes),
    })
}

// 保存したファイルを開くと、描画オブジェクトが、枠と4つを持って戻る。開いただけでは、`usage`も`draw`も呼ばない。
#[test]
fn opening_a_saved_drawing_restores_it_without_calling_the_plugin() {
    let (mut model, added) = model_with_a_drawing();
    let bytes = saved(&mut model);
    let mut opened = model_with_functions();

    let effects = open(&mut opened, bytes);

    assert_eq!(effects, []);
    let [restored] = &drawings_of(&opened)[..] else {
        panic!("one drawing is restored");
    };
    assert_eq!(
        (
            restored.x(),
            restored.y(),
            restored.width(),
            restored.height(),
            restored.plugin(),
            restored.plugin_version(),
            restored.arguments(),
            restored.svg(),
        ),
        (
            added.x(),
            added.y(),
            added.width(),
            added.height(),
            added.plugin(),
            added.plugin_version(),
            added.arguments(),
            added.svg(),
        )
    );
}
