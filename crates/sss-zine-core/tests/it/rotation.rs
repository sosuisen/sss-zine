use serde_json::{Value, json};
use sss_zine_core::{Event, Model, SelectedEvent};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Object, ReadZineError, Rotation, read_zine};

use super::opacity::{file_with_looks, model_with_three_kinds, select};
use super::saving::{manifest, saved, written};

fn rotate(model: &mut Model, tenths: i32) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::RotationChanged(
            Rotation::new(tenths).unwrap(),
        ));
}

fn rotations(model: &Model) -> Vec<i32> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.rotation().tenths())
        .collect()
}

// 新しい描画オブジェクト、画像、テキストオブジェクトの角度は、0度である。
#[test]
fn new_objects_are_not_rotated() {
    let model = model_with_three_kinds();

    assert_eq!(rotations(&model), [0, 0, 0]);
}

// 角度が変わるのは、選択されているオブジェクトだけである。ほかのオブジェクトと選択は変わらない。画像、描画オブジェクト、テキストオブジェクトの順に、1つずつ選択して変える。
#[test]
fn rotation_changes_only_on_the_selected_object() {
    let mut model = model_with_three_kinds();

    select(&mut model, 1);
    rotate(&mut model, 125);
    assert_eq!(rotations(&model), [0, 125, 0]);
    select(&mut model, 0);
    rotate(&mut model, -900);
    select(&mut model, 2);
    rotate(&mut model, 1800);

    assert_eq!(rotations(&model), [-900, 125, 1800]);
    let selected = model.selected_object().map(Object::id);
    assert_eq!(selected, Some(model.sheet().unwrap().objects()[2].id()));
}

// 角度を変えても、位置と大きさは変わらない。
#[test]
fn rotation_keeps_the_place_and_the_size() {
    let mut model = model_with_three_kinds();
    let frame = |model: &Model| {
        let object = &model.sheet().unwrap().objects()[1];
        (object.x(), object.y(), object.width(), object.height())
    };
    let before = frame(&model);
    select(&mut model, 1);

    rotate(&mut model, 450);

    assert_eq!(frame(&model), before);
}

// 角度を変えると、保存していない変更になる。今と同じ値では、ならない。
#[test]
fn changed_rotation_is_an_unsaved_change() {
    let mut model = model_with_three_kinds();
    written(&mut model, true);

    rotate(&mut model, 0);
    assert!(!model.has_unsaved_changes());
    rotate(&mut model, 1);

    assert!(model.has_unsaved_changes());
}

// 複製は、元の角度を持つ。
#[test]
fn duplicate_has_the_rotation_of_the_original() {
    let mut model = model_with_three_kinds();
    select(&mut model, 2);
    rotate(&mut model, -451);

    model.handle(Event::DuplicatePressed { random: 5 });

    assert_eq!(rotations(&model), [0, 0, -451, -451]);
}

// 角度は、どの種類のオブジェクトの項目にも、度を表す数の`rotation`として保存される。小数の部分が0の角度は、整数の形で書かれる。
#[test]
fn rotation_is_saved_in_degrees_in_the_manifest() {
    let mut model = model_with_three_kinds();
    select(&mut model, 0);
    rotate(&mut model, 125);
    select(&mut model, 1);
    rotate(&mut model, -900);

    let manifest = manifest(&saved(&mut model));

    let saved: Vec<Value> = manifest["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["rotation"].clone())
        .collect();
    assert_eq!(saved, [json!(12.5), json!(-90), json!(0)]);
    assert!(saved[1].is_i64() && saved[2].is_u64());
}

// 保存した角度は、読み解いても同じである。
#[test]
fn saved_rotation_is_read_back_as_it_was() {
    let mut model = model_with_three_kinds();
    select(&mut model, 0);
    rotate(&mut model, -1);
    select(&mut model, 2);
    rotate(&mut model, 1799);

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let values: Vec<i32> = read
        .objects()
        .iter()
        .map(|object| object.rotation().tenths())
        .collect();
    assert_eq!(values, [-1, 0, 1799]);
}

// 角度が、-180から180までの、小数1桁までの数でないファイルは、読み解けない。範囲の外の数、小数2桁の数、文字列、真偽値で確かめる。画像、テキスト、描画のどのオブジェクトの項目でも同じである。
#[test]
fn file_with_a_rotation_out_of_its_range_or_step_is_refused() {
    for rotation in [
        json!(180.1),
        json!(-180.1),
        json!(360),
        json!(12.55),
        json!(0.01),
        json!("12"),
        json!(true),
    ] {
        for kind in 0..3 {
            let mut rotations = [None, None, None];
            rotations[kind] = Some(rotation.clone());
            let file = file_with_looks("rotation", rotations);

            assert_eq!(
                read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
                ReadZineError::Invalid,
                "{rotation} at {kind}"
            );
        }
    }
}
