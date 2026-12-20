use serde_json::{Value, json};
use sss_zine_core::{Event, Model, SelectedEvent};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Opacity, ReadZineError, read_zine};

use super::drawing::click_drawing;
use super::drawing::svg;
use super::drawing_file::model_with_a_drawing;
use super::images::{drop_at, png};
use super::reading::{rgba_png, zip_of};
use super::saving::{manifest, saved, written};
use super::text::add_text;

pub(super) fn model_with_three_kinds() -> Model {
    let (mut model, _) = model_with_a_drawing();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    model
}

pub(super) fn select(model: &mut Model, index: usize) {
    let object = &model.sheet().unwrap().objects()[index];
    let id = object.id();
    if object.as_drawing().is_some() {
        click_drawing(model, id, 0);
    } else {
        model.handle(Event::ObjectClicked(id));
    }
}

fn set_opacity(model: &mut Model, text: &str) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::OpacityChanged(Opacity::parse(text).unwrap()));
}

fn opacities(model: &Model) -> Vec<u32> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.opacity().get())
        .collect()
}

// 不透明度は、入力欄の文字列から作られる。0と100も、不透明度になる。全角の数字も読む。
#[test]
fn opacity_is_parsed_from_the_text_of_the_field() {
    for (text, opacity) in [("50", 50), ("0", 0), ("100", 100), ("４０", 40)] {
        assert_eq!(Opacity::parse(text).unwrap().get(), opacity, "{text:?}");
    }
}

// 0から100までの整数でない文字列は、不透明度にならない。
#[test]
fn text_that_is_not_a_whole_number_from_0_to_100_is_not_an_opacity() {
    for text in [
        "",
        " ",
        "101",
        "-1",
        "1.5",
        "50%",
        " 5",
        "5 ",
        "abc",
        "4294967296",
    ] {
        assert!(Opacity::parse(text).is_err(), "{text:?}");
    }
}

// 新しい描画オブジェクト、画像、テキストオブジェクトの不透明度は、100%である。
#[test]
fn new_objects_are_fully_opaque() {
    let model = model_with_three_kinds();

    assert_eq!(opacities(&model), [100, 100, 100]);
}

// 不透明度が変わるのは、選択されているオブジェクトだけである。ほかのオブジェクトと選択は変わらない。描画オブジェクト、画像、テキストオブジェクトの順に、1つずつ選択して変える。
#[test]
fn opacity_changes_only_on_the_selected_object() {
    let mut model = model_with_three_kinds();

    select(&mut model, 1);
    set_opacity(&mut model, "40");
    assert_eq!(opacities(&model), [100, 40, 100]);
    select(&mut model, 0);
    set_opacity(&mut model, "0");
    select(&mut model, 2);
    set_opacity(&mut model, "75");

    assert_eq!(opacities(&model), [0, 40, 75]);
    let selected = model.selected_object().map(sss_zine_document::Object::id);
    assert_eq!(selected, Some(model.sheet().unwrap().objects()[2].id()));
}

// 不透明度を変えると、保存していない変更になる。今と同じ値では、ならない。
#[test]
fn changed_opacity_is_an_unsaved_change() {
    let mut model = model_with_three_kinds();
    written(&mut model, true);

    set_opacity(&mut model, "100");
    assert!(!model.has_unsaved_changes());
    set_opacity(&mut model, "99");

    assert!(model.has_unsaved_changes());
}

// 不透明度は、どの種類のオブジェクトの項目にも、`opacity`として保存される。
#[test]
fn opacity_is_saved_in_the_manifest() {
    let mut model = model_with_three_kinds();
    select(&mut model, 0);
    set_opacity(&mut model, "0");
    select(&mut model, 1);
    set_opacity(&mut model, "35");

    let manifest = manifest(&saved(&mut model));

    let saved: Vec<Value> = manifest["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["opacity"].clone())
        .collect();
    assert_eq!(saved, [json!(0), json!(35), json!(100)]);
}

// 保存した不透明度は、読み解いても同じである。
#[test]
fn saved_opacity_is_read_back_as_it_was() {
    let mut model = model_with_three_kinds();
    select(&mut model, 0);
    set_opacity(&mut model, "12");
    select(&mut model, 2);
    set_opacity(&mut model, "0");

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let values: Vec<u32> = read
        .objects()
        .iter()
        .map(|object| object.opacity().get())
        .collect();
    assert_eq!(values, [12, 100, 0]);
}

fn file_with_opacities(opacities: [Option<Value>; 3]) -> Vec<u8> {
    file_with_looks("opacity", opacities)
}

pub(super) fn file_with_looks(key: &str, values: [Option<Value>; 3]) -> Vec<u8> {
    let mut objects = [
        json!({
            "type": "image",
            "x": 40, "y": 60, "width": 4, "height": 3,
            "file": "images/1.png",
            "name": "sample.png"
        }),
        json!({
            "type": "text",
            "x": 0, "y": 0, "width": 400, "height": 120,
            "font_size": 32,
            "text": "sample"
        }),
        json!({
            "type": "drawing",
            "x": 1, "y": 2, "width": 20, "height": 10,
            "plugin": "shapes/star.wasm",
            "plugin_version": 1,
            "arguments": [],
            "file": "drawings/1.svg"
        }),
    ];
    for (object, value) in objects.iter_mut().zip(values) {
        if let Some(value) = value {
            object[key] = value;
        }
    }
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": objects
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/1.png", rgba_png(4, 3)),
        ("drawings/1.svg", svg(20, 10).into_bytes()),
    ])
}

fn opacities_read(file: &[u8]) -> Vec<u32> {
    read_zine(file, MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.opacity().get())
        .collect()
}

// 不透明度の項目がない古いファイルは、画像、テキスト、描画のどのオブジェクトも100%として読み解ける。
#[test]
fn file_without_opacity_is_read_as_fully_opaque() {
    let file = file_with_opacities([None, None, None]);

    assert_eq!(opacities_read(&file), [100, 100, 100]);
}

// 不透明度がnullの項目も、100%として読み解ける。
#[test]
fn null_opacity_is_read_as_fully_opaque() {
    let file = file_with_opacities([Some(Value::Null), Some(json!(20)), Some(Value::Null)]);

    assert_eq!(opacities_read(&file), [100, 20, 100]);
}

// 不透明度が0から100までの整数でないファイルは、読み解けない。101、負の数、小数、文字列で確かめる。画像、テキスト、描画のどのオブジェクトの項目でも同じである。
#[test]
fn file_with_an_opacity_that_is_not_a_whole_number_from_0_to_100_is_refused() {
    for opacity in [json!(101), json!(-1), json!(50.5), json!("50")] {
        for kind in 0..3 {
            let mut opacities = [None, None, None];
            opacities[kind] = Some(opacity.clone());
            let file = file_with_opacities(opacities);

            assert_eq!(
                read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
                ReadZineError::Invalid,
                "{opacity} at {kind}"
            );
        }
    }
}
