use serde_json::{Value, json};
use sss_zine_core::{Event, Model, SelectedEvent};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Opacity, read_zine};

use super::drawing::click_drawing;
use super::drawing_file::model_with_a_drawing;
use super::images::{drop_at, png};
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
