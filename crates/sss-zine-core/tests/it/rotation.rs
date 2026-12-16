use serde_json::{Value, json};
use sss_zine_core::{
    Event, MAX_SAVE_FILE_SIZE, Model, Object, ReadZineError, Rotation, SelectedEvent, read_zine,
};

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

// 角度は、10分の1度を1とする整数から作られる。-179.9度から180度までが、角度になる。
#[test]
fn rotation_is_made_from_tenths_of_a_degree() {
    for tenths in [0, 1, -1, 125, -900, 1800, -1799] {
        let rotation = Rotation::new(tenths).unwrap();

        assert_eq!(rotation.tenths(), tenths, "{tenths}");
        assert_eq!(rotation.degrees(), f64::from(tenths) / 10., "{tenths}");
    }
}

// -180度は、180度の角度になる。2つは、同じ向きだからである。
#[test]
fn minus_180_degrees_is_180_degrees() {
    assert_eq!(Rotation::new(-1800), Rotation::new(1800));
    assert_eq!(Rotation::new(-1800).unwrap().tenths(), 1800);
}

// -180度より小さい数と、180度より大きい数は、角度にならない。
#[test]
fn tenths_outside_the_range_are_not_a_rotation() {
    for tenths in [1801, -1801, 3600, i32::MAX, i32::MIN] {
        assert!(Rotation::new(tenths).is_err(), "{tenths}");
    }
}

// 角度の既定の値は、0度である。
#[test]
fn zero_rotation_is_0_degrees() {
    assert_eq!(Rotation::ZERO.tenths(), 0);
}

// 新しい描画オブジェクト、画像、テキストオブジェクトの角度は、0度である。
#[test]
fn new_objects_are_not_rotated() {
    let model = model_with_three_kinds();

    assert_eq!(rotations(&model), [0, 0, 0]);
}

// 角度が変わるのは、選択されているオブジェクトだけである。ほかのオブジェクトと選択は変わらない。描画オブジェクト、画像、テキストオブジェクトの順に、1つずつ選択して変える。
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

fn rotations_read(file: &[u8]) -> Vec<i32> {
    read_zine(file, MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.rotation().tenths())
        .collect()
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

// 角度の項目がない古いファイルと、角度がnullの項目は、0度として読み解ける。
#[test]
fn file_without_rotation_or_with_null_is_read_as_not_rotated() {
    let without = file_with_looks("rotation", [None, None, None]);
    let null = file_with_looks(
        "rotation",
        [Some(Value::Null), Some(json!(30.5)), Some(Value::Null)],
    );

    assert_eq!(rotations_read(&without), [0, 0, 0]);
    assert_eq!(rotations_read(&null), [0, 305, 0]);
}

// 角度が-180のファイルは、180度として読み解ける。180と、-179.9も読み解ける。
#[test]
fn rotation_of_minus_180_is_read_as_180() {
    let file = file_with_looks(
        "rotation",
        [Some(json!(-180)), Some(json!(180)), Some(json!(-179.9))],
    );

    assert_eq!(rotations_read(&file), [1800, 1800, -1799]);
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
