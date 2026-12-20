use std::collections::HashSet;

use drawing_function_api::{FieldType, UsageInfo};
use serde_json::{Value, json};
use sss_zine_core::{DrawingPanel, Effect, Event, FileEffect, Model, Selection};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ObjectId, read_zine};

use super::drawing::{STAR, field, model_with_functions};
use super::drawing_file::open;
use super::images::model_with_sheet;
use super::opacity::select;
use super::saving::{entry, manifest, saved, written};
use super::support::{rgba_png, svg, zip_of};

const IMAGE: usize = 0;
const TEXT: usize = 1;
const DRAWING: usize = 2;

fn file_with_three_kinds() -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [
            {
                "type": "image",
                "x": 40, "y": 60, "width": 40, "height": 30,
                "file": "images/1.png",
                "name": "sample.png",
                "opacity": 40, "blend": "multiply"
            },
            {
                "type": "text",
                "x": 100, "y": 120, "width": 400, "height": 120,
                "font_size": 32, "font_family": "Sample Serif", "color": "#123456",
                "bold": true, "italic": true, "align": "center",
                "letter_spacing": 10, "line_height": 150,
                "shadow": true, "shadow_x": -3, "shadow_y": 7, "shadow_blur": 4,
                "shadow_color": "#ff0000",
                "text": "sample\ntext",
                "opacity": 70, "blend": "screen"
            },
            {
                "type": "drawing",
                "x": 300, "y": 400, "width": 200, "height": 100,
                "plugin": STAR,
                "plugin_version": 3,
                "arguments": [
                    { "name": "points", "type": "integer", "value": 7 },
                    { "name": "seed", "type": "integer", "value": 12345 }
                ],
                "file": "drawings/1.svg",
                "opacity": 55, "blend": "multiply"
            }
        ]
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/1.png", rgba_png(4, 3)),
        ("drawings/1.svg", svg(200, 100).into_bytes()),
    ])
}

fn opened(mut model: Model) -> Model {
    open(&mut model, file_with_three_kinds());
    model
}

fn duplicate(model: &mut Model) -> Vec<Effect> {
    model.handle(Event::DuplicatePressed { random: 5 })
}

fn ids(model: &Model) -> Vec<ObjectId> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(sss_zine_document::Object::id)
        .collect()
}

fn without_place(mut entry: Value) -> Value {
    let object = entry.as_object_mut().unwrap();
    for key in ["x", "y", "file"] {
        object.remove(key);
    }
    entry
}

// 選択しているオブジェクトを複製すると、複製は、重ね順で元の1つ上に入り、元から右と下に16pxずれる。複製は、位置のほかは、元の値をすべて持つ。保存すると、画像のファイルとSVGも、元と同じ中身で入る。画像、テキスト、描画オブジェクトのどれも同じである。
#[test]
fn duplicate_is_put_above_the_original_with_every_value_and_moved_by_16() {
    for index in [IMAGE, TEXT, DRAWING] {
        let mut model = opened(model_with_functions());
        select(&mut model, index);
        let before = ids(&model);

        duplicate(&mut model);

        let after = ids(&model);
        assert_eq!(after.len(), 4, "{index}");
        let mut others = after.clone();
        let copy = others.remove(index + 1);
        assert_eq!(others, before, "{index}");
        assert!(!before.contains(&copy), "{index}");
        let bytes = saved(&mut model);
        let objects = manifest(&bytes)["objects"].clone();
        let (original, duplicate) = (&objects[index], &objects[index + 1]);
        assert_eq!(
            duplicate["x"],
            json!(original["x"].as_i64().unwrap() + 16),
            "{index}"
        );
        assert_eq!(
            duplicate["y"],
            json!(original["y"].as_i64().unwrap() + 16),
            "{index}"
        );
        assert_eq!(
            without_place(duplicate.clone()),
            without_place(original.clone()),
            "{index}"
        );
        if let Some(file) = original["file"].as_str() {
            let copied = duplicate["file"].as_str().unwrap();
            assert_ne!(file, copied, "{index}");
            assert_eq!(entry(&bytes, copied), entry(&bytes, file), "{index}");
        }
    }
}

// 画像とテキストオブジェクトを複製すると、複製が選択される。何も呼ばない。
#[test]
fn duplicate_of_an_image_or_a_text_is_selected() {
    for (index, selection) in [
        (IMAGE, Selection::ImageSelected as fn(ObjectId) -> Selection),
        (TEXT, Selection::TextSelected),
    ] {
        let mut model = opened(model_with_functions());
        select(&mut model, index);

        let effects = duplicate(&mut model);

        assert_eq!(effects, [], "{index}");
        assert_eq!(
            model.selection(),
            selection(ids(&model)[index + 1]),
            "{index}"
        );
    }
}

// 描画オブジェクトを複製すると、複製が選択され、パネルで描画オブジェクトを選択したときと同じに、そのプラグインバージョンで`usage`を呼ぶ。`usage`が返っても、`draw`は呼ばず、複製の引数は元のままである。
#[test]
fn duplicate_of_a_drawing_is_selected_and_asks_for_its_fields() {
    let mut model = opened(model_with_functions());
    select(&mut model, DRAWING);

    let effects = duplicate(&mut model);
    let after_usage = model.handle(Event::UsageReturned(Ok(UsageInfo {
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
            field("seed", FieldType::Seed { default: None }),
        ],
    })));

    assert_eq!(
        model.selection(),
        Selection::DrawingSelected(ids(&model)[DRAWING + 1])
    );
    assert_eq!(
        effects,
        [Effect::File(FileEffect::CallUsage {
            plugin: STAR.to_owned(),
            plugin_version: Some(3),
        })]
    );
    assert_eq!(after_usage, []);
    let objects = model.sheet().unwrap().objects();
    assert_eq!(
        objects[DRAWING + 1].as_drawing().unwrap().arguments(),
        objects[DRAWING].as_drawing().unwrap().arguments()
    );
}

// 描画関数の一覧にないプラグインの描画オブジェクトも、複製できる。複製が選択され、パネルはプラグインがないことを示す。何も呼ばない。
#[test]
fn drawing_without_its_plugin_is_duplicated() {
    let mut model = opened(model_with_sheet());
    select(&mut model, DRAWING);

    let effects = duplicate(&mut model);

    assert_eq!(effects, []);
    assert_eq!(ids(&model).len(), 4);
    assert_eq!(
        model.selection(),
        Selection::DrawingSelected(ids(&model)[DRAWING + 1])
    );
    assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Missing));
}

// 続けて2回複製すると、2回目は、選択されている1つ目の複製を複製する。2つ目の複製は、1つ目の1つ上に、さらに16pxずれて入る。
#[test]
fn duplicating_twice_duplicates_the_duplicate() {
    let mut model = opened(model_with_functions());
    select(&mut model, IMAGE);

    duplicate(&mut model);
    duplicate(&mut model);

    let objects = model.sheet().unwrap().objects();
    let places: Vec<(f64, f64)> = objects[..3]
        .iter()
        .map(|object| (object.x(), object.y()))
        .collect();
    assert_eq!(places, [(40., 60.), (56., 76.), (72., 92.)]);
    assert_eq!(model.selection(), Selection::ImageSelected(objects[2].id()));
}

// 複製すると、保存していない変更になる。保存して読み解くと、複製は残っている。
#[test]
fn duplicate_is_an_unsaved_change_and_is_saved() {
    let mut model = opened(model_with_functions());
    written(&mut model, true);
    select(&mut model, TEXT);
    assert!(!model.has_unsaved_changes());

    duplicate(&mut model);

    assert!(model.has_unsaved_changes());
    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();
    assert_eq!(read.objects().len(), 4);
    assert_eq!(
        read.objects()[TEXT + 1].as_text().unwrap().text(),
        "sample\ntext"
    );
}

// 何も選択していないときに複製のボタンが押されても、何も変わらない。
#[test]
fn duplicate_without_a_selection_does_nothing() {
    let mut model = opened(model_with_functions());
    let before = model.sheet().unwrap().clone();

    let effects = duplicate(&mut model);

    assert_eq!(effects, []);
    assert_eq!(model.sheet().unwrap(), &before);
    assert_eq!(model.selection(), Selection::NoSelection);
}

// 元が座標の数の上限の近くにあっても、複製は上限で止まった所に置かれ、落ちない。
#[test]
fn duplicate_near_the_largest_place_stops_at_it() {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [{
            "type": "text",
            "x": i32::MAX - 8, "y": i32::MAX - 8, "width": 400, "height": 120,
            "font_size": 32,
            "text": "sample"
        }]
    });
    let mut model = model_with_sheet();
    open(
        &mut model,
        zip_of(&[("manifest.json", manifest.to_string().into_bytes())]),
    );
    select(&mut model, 0);

    duplicate(&mut model);

    let copy = &model.sheet().unwrap().objects()[1];
    let largest = f64::from(i32::MAX);
    assert_eq!((copy.x(), copy.y()), (largest, largest));
}

// 複製のあとに追加したオブジェクトも、ほかのどのオブジェクトとも違うIDを持つ。
#[test]
fn object_added_after_a_duplicate_has_its_own_id() {
    let mut model = opened(model_with_functions());
    select(&mut model, IMAGE);
    duplicate(&mut model);

    model.handle(Event::AddTextPressed);

    let all = ids(&model);
    assert_eq!(all.len(), 5);
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), 5);
}
