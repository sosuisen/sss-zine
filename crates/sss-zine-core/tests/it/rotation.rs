use sss_zine_core::{Event, Model, Object, Rotation, SelectedEvent};

use super::opacity::{model_with_three_kinds, select};
use super::saving::written;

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
