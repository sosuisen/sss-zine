use serde_json::{Value, json};
use sss_zine_core::{Model, SelectedEvent};
use sss_zine_document::{BlendMode, MAX_SAVE_FILE_SIZE, ReadZineError, read_zine};

use super::opacity::{file_with_looks, model_with_three_kinds, select};
use super::saving::{manifest, saved, written};

fn set_blend(model: &mut Model, blend: BlendMode) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::BlendChanged(blend));
}

fn blends_of(objects: &[sss_zine_document::Object]) -> Vec<BlendMode> {
    objects
        .iter()
        .map(sss_zine_document::Object::blend)
        .collect()
}

fn blends(model: &Model) -> Vec<BlendMode> {
    blends_of(model.sheet().unwrap().objects())
}

// 合成方法は、通常、乗算、スクリーンの3つで、この順に並ぶ。
#[test]
fn blend_modes_are_normal_multiply_and_screen() {
    assert_eq!(
        BlendMode::ALL,
        [BlendMode::Normal, BlendMode::Multiply, BlendMode::Screen]
    );
}

// 新しい描画オブジェクト、画像、テキストオブジェクトの合成方法は、通常である。
#[test]
fn new_objects_are_blended_normally() {
    let model = model_with_three_kinds();

    assert_eq!(blends(&model), [BlendMode::Normal; 3]);
}

// 合成方法が変わるのは、選択されているオブジェクトだけである。ほかのオブジェクトと選択は変わらない。描画オブジェクト、画像、テキストオブジェクトの順に、1つずつ選択して変える。
#[test]
fn blend_mode_changes_only_on_the_selected_object() {
    let mut model = model_with_three_kinds();

    select(&mut model, 1);
    set_blend(&mut model, BlendMode::Multiply);
    assert_eq!(
        blends(&model),
        [BlendMode::Normal, BlendMode::Multiply, BlendMode::Normal]
    );
    select(&mut model, 0);
    set_blend(&mut model, BlendMode::Screen);
    select(&mut model, 2);
    set_blend(&mut model, BlendMode::Multiply);

    assert_eq!(
        blends(&model),
        [BlendMode::Screen, BlendMode::Multiply, BlendMode::Multiply]
    );
    let selected = model.selected_object().map(sss_zine_document::Object::id);
    assert_eq!(selected, Some(model.sheet().unwrap().objects()[2].id()));
}

// 合成方法を変えると、保存していない変更になる。今と同じ値では、ならない。
#[test]
fn changed_blend_mode_is_an_unsaved_change() {
    let mut model = model_with_three_kinds();
    written(&mut model, true);

    set_blend(&mut model, BlendMode::Normal);
    assert!(!model.has_unsaved_changes());
    set_blend(&mut model, BlendMode::Screen);

    assert!(model.has_unsaved_changes());
}

// 合成方法は、どの種類のオブジェクトの項目にも、`blend`として、"normal"、"multiply"、"screen"のどれかで保存される。
#[test]
fn blend_mode_is_saved_in_the_manifest() {
    let mut model = model_with_three_kinds();
    select(&mut model, 0);
    set_blend(&mut model, BlendMode::Multiply);
    select(&mut model, 1);
    set_blend(&mut model, BlendMode::Screen);

    let manifest = manifest(&saved(&mut model));

    let saved: Vec<Value> = manifest["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["blend"].clone())
        .collect();
    assert_eq!(saved, [json!("multiply"), json!("screen"), json!("normal")]);
}

fn blends_read(file: &[u8]) -> Vec<BlendMode> {
    blends_of(read_zine(file, MAX_SAVE_FILE_SIZE).unwrap().objects())
}

// 保存した合成方法は、読み解いても同じである。
#[test]
fn saved_blend_mode_is_read_back_as_it_was() {
    let mut model = model_with_three_kinds();
    select(&mut model, 0);
    set_blend(&mut model, BlendMode::Screen);
    select(&mut model, 2);
    set_blend(&mut model, BlendMode::Multiply);

    let read = blends_read(&saved(&mut model));

    assert_eq!(
        read,
        [BlendMode::Screen, BlendMode::Normal, BlendMode::Multiply]
    );
}

// 合成方法の項目がない古いファイルと、合成方法がnullの項目は、画像、テキスト、描画のどのオブジェクトも、通常として読み解ける。
#[test]
fn file_without_blend_mode_is_read_as_normal() {
    let without = file_with_looks("blend", [None, None, None]);
    let null = file_with_looks(
        "blend",
        [Some(Value::Null), Some(json!("screen")), Some(Value::Null)],
    );

    assert_eq!(blends_read(&without), [BlendMode::Normal; 3]);
    assert_eq!(
        blends_read(&null),
        [BlendMode::Normal, BlendMode::Screen, BlendMode::Normal]
    );
}

// 合成方法が"normal"、"multiply"、"screen"のどれでもないファイルは、読み解けない。知らない名前、大文字、数、空の文字列で確かめる。画像、テキスト、描画のどのオブジェクトの項目でも同じである。
#[test]
fn file_with_an_unknown_blend_mode_is_refused() {
    for blend in [json!("overlay"), json!("Multiply"), json!(1), json!("")] {
        for kind in 0..3 {
            let mut blends = [None, None, None];
            blends[kind] = Some(blend.clone());
            let file = file_with_looks("blend", blends);

            assert_eq!(
                read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
                ReadZineError::Invalid,
                "{blend} at {kind}"
            );
        }
    }
}
