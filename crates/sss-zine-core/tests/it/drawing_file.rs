use std::path::PathBuf;

use drawing_function_api::{ChoiceItem, FieldType, Localized, UsageInfo, Value as Input};
use serde_json::{Value, json};
use sss_zine_core::{DrawingFields, DrawingPanel, Event, Model, Selection};
use sss_zine_document::{DrawingObject, MAX_SAVE_FILE_SIZE, ReadZineError, read_zine};

use super::drawing::{
    choose_star, click_drawing, drawing, drawings_of, field, model_with_functions, svg,
};
use super::reading::zip_of;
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
                        label: vec![Localized::new("ja", "とがる")],
                    }],
                    default: "sharp".to_owned(),
                },
            ),
            field(
                "fill",
                FieldType::Color {
                    default: "FFD700".to_owned(),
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
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));
    let added = drawings_of(&model).pop().unwrap();
    (model, added)
}

// 保存の中身には、描画オブジェクトが、位置、枠の大きさ、プラグインの場所、プラグインバージョン、引数の並び、zipの中のSVGの名前、不透明度、表示するかを持って並ぶ。引数は、名前と型と値を持つ。SVGは、`drawings/`の下に、描画オブジェクトだけを下から数えた番号で入る。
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
                { "name": "fill", "type": "color", "value": "FFD700" },
                { "name": "seed", "type": "seed", "value": 7 }
            ],
            "file": "drawings/1.svg",
            "opacity": 100,
            "blend": "normal",
            "rotation": 0,
            "visible": true,
            "flip_horizontal": false,
            "flip_vertical": false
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

fn drawing_manifest(drawing: Value) -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [drawing]
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("drawings/1.svg", svg(20, 10).into_bytes()),
        ("drawings/bad.svg", vec![0xff, 0xfe]),
    ])
}

fn drawing_entry() -> Value {
    json!({
        "type": "drawing",
        "x": 1, "y": 2, "width": 20, "height": 10,
        "plugin": "shapes/star.wasm",
        "plugin_version": 1,
        "arguments": [{ "name": "fill", "type": "color", "value": "ffd700" }],
        "file": "drawings/1.svg"
    })
}

fn with(key: &str, value: Value) -> Value {
    let mut entry = drawing_entry();
    entry[key] = value;
    entry
}

// 描画オブジェクトの項目が合わないファイルは、開けない。プラグインの場所が空、プラグインバージョンが0、枠の幅か高さが0、引数の名前が空、引数の型が表にない、型と値が合わない、整数やseedが範囲の外、色が16進数の6桁でない、SVGのファイルがない、SVGがUTF-8でない、のどれかのときである。
#[test]
fn file_with_a_broken_drawing_is_refused() {
    let argument = |name: &str, kind: &str, value: Value| {
        with(
            "arguments",
            json!([{ "name": name, "type": kind, "value": value }]),
        )
    };
    let cases = [
        ("empty plugin", with("plugin", json!(""))),
        ("plugin version 0", with("plugin_version", json!(0))),
        ("width 0", with("width", json!(0))),
        ("height 0", with("height", json!(0))),
        ("empty name", argument("", "seed", json!(1))),
        ("unknown type", argument("a", "text", json!("x"))),
        ("type and value", argument("a", "integer", json!("5"))),
        (
            "integer out of range",
            argument("a", "integer", json!(2_147_483_648_u64)),
        ),
        ("seed out of range", argument("a", "seed", json!(-1))),
        ("short color", argument("a", "color", json!("ffd70"))),
        ("long color", argument("a", "color", json!("ffd7000"))),
        (
            "color with opacity",
            argument("a", "color", json!("ffd700ff")),
        ),
        ("color not hex", argument("a", "color", json!("ffd70z"))),
        ("missing svg", with("file", json!("drawings/2.svg"))),
        ("svg not utf-8", with("file", json!("drawings/bad.svg"))),
    ];
    assert!(read_zine(&drawing_manifest(drawing_entry()), MAX_SAVE_FILE_SIZE).is_ok());
    for (case, entry) in cases {
        assert_eq!(
            read_zine(&drawing_manifest(entry), MAX_SAVE_FILE_SIZE).unwrap_err(),
            ReadZineError::Invalid,
            "{case}"
        );
    }
}

// 起動のときの一覧にないプラグインの描画オブジェクトを選択すると、`usage`を呼ばず、パネルはプラグインがないことを示す。
#[test]
fn clicking_a_drawing_of_a_missing_plugin_calls_nothing() {
    let (mut model, _) = model_with_a_drawing();
    let bytes = saved(&mut model);
    let mut opened = super::images::model_with_sheet();
    open(&mut opened, bytes);
    let id = drawings_of(&opened)[0].id();

    let effects = click_drawing(&mut opened, id, 9);

    assert_eq!(effects, []);
    assert_eq!(opened.selection(), Selection::DrawingSelected(id));
    assert_eq!(opened.drawing_panel(), Some(&DrawingPanel::Missing));
}

// 選択した描画オブジェクトの入力欄の値は、引数を名前で`usage`のフィールドと突き合わせて作る。名前と型が合う引数は、その値を入れ、今の制約に合わなければ初期値を入れる。型が違う引数と、引数にないフィールドは、初期値を入れ、初期値のないseedには選択したときの乱数を入れる。`usage`にない引数は出さない。描画オブジェクトの引数とSVGは変えない。
#[test]
fn panel_values_match_the_arguments_by_name_and_type() {
    let (mut model, added) = model_with_a_drawing();
    model.handle(Event::AddTextPressed);
    model.handle(Event::DrawingClicked {
        id: added.id(),
        random: 9,
    });
    let fields = vec![
        field(
            "points",
            FieldType::Integer {
                min: 3,
                max: 4,
                default: 3,
            },
        ),
        field(
            "inner",
            FieldType::Float {
                min: 0.1,
                max: 0.9,
                default: 0.5,
            },
        ),
        field(
            "corner",
            FieldType::Integer {
                min: 0,
                max: 9,
                default: 1,
            },
        ),
        field("seed", FieldType::Seed { default: None }),
        field("extra", FieldType::Seed { default: None }),
        field(
            "size",
            FieldType::Color {
                default: "000000".to_owned(),
            },
        ),
    ];

    model.handle(Event::UsageReturned(Ok(UsageInfo {
        plugin_version: 3,
        fields: fields.clone(),
    })));

    assert_eq!(
        model.drawing_panel(),
        Some(&DrawingPanel::Fields(DrawingFields {
            fields,
            values: vec![
                Input::Integer(3),
                Input::Float(0.4),
                Input::Integer(1),
                Input::Seed(7),
                Input::Seed(9),
                Input::Color("000000".to_owned()),
            ],
            failure: None,
        }))
    );
    assert_eq!(drawings_of(&model), [added]);
}

// 引数の小数は、開いても、保存したときと同じ値に戻る。小数を読むときに、最後の桁がずれない。
#[test]
fn float_argument_is_read_back_exactly() {
    let value = 39.430_133_835_633_676;
    let entry = with(
        "arguments",
        json!([{ "name": "a", "type": "float", "value": value }]),
    );
    let mut model = model_with_functions();

    open(&mut model, drawing_manifest(entry));

    assert_eq!(
        drawings_of(&model)[0].arguments()[0].value,
        Input::Float(value)
    );
}
