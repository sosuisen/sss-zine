use serde_json::{Value, json};
use sss_zine_core::{Event, Model, SelectedEvent};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Object, Rotation, read_zine};

use super::opacity::{model_with_three_kinds, select};
use super::saving::{manifest, saved, written};

fn press(model: &mut Model, event: SelectedEvent) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(event);
}

fn flips_of(objects: &[Object]) -> Vec<(bool, bool)> {
    objects
        .iter()
        .map(|object| {
            (
                object.is_flipped_horizontally(),
                object.is_flipped_vertically(),
            )
        })
        .collect()
}

fn flips(model: &Model) -> Vec<(bool, bool)> {
    flips_of(model.sheet().unwrap().objects())
}

fn flips_read(file: &[u8]) -> Vec<(bool, bool)> {
    flips_of(read_zine(file, MAX_SAVE_FILE_SIZE).unwrap().objects())
}

// 新しい描画オブジェクト、画像、テキストオブジェクトは、反転していない。
#[test]
fn new_objects_are_not_flipped() {
    let model = model_with_three_kinds();

    assert_eq!(flips(&model), [(false, false); 3]);
}

// 反転のボタンを押すと、選択しているオブジェクトだけの反転が切り替わる。もう一度押すと、元に戻る。どの種類のオブジェクトも同じである。
#[test]
fn flip_toggles_only_on_the_selected_object() {
    let mut model = model_with_three_kinds();

    select(&mut model, 0);
    press(&mut model, SelectedEvent::FlipHorizontallyPressed);
    select(&mut model, 1);
    press(&mut model, SelectedEvent::FlipVerticallyPressed);
    select(&mut model, 2);
    press(&mut model, SelectedEvent::FlipHorizontallyPressed);
    press(&mut model, SelectedEvent::FlipVerticallyPressed);
    assert_eq!(flips(&model), [(true, false), (false, true), (true, true)]);

    press(&mut model, SelectedEvent::FlipHorizontallyPressed);
    press(&mut model, SelectedEvent::FlipVerticallyPressed);

    assert_eq!(
        flips(&model),
        [(true, false), (false, true), (false, false)]
    );
    let selected = model.selected_object().map(Object::id);
    assert_eq!(selected, Some(model.sheet().unwrap().objects()[2].id()));
}

// 反転しても、位置、大きさ、角度は変わらない。
#[test]
fn flipping_keeps_the_frame_and_the_rotation() {
    let mut model = model_with_three_kinds();
    select(&mut model, 1);
    press(
        &mut model,
        SelectedEvent::RotationChanged(Rotation::new(300).unwrap()),
    );
    let frame = |model: &Model| {
        let object = &model.sheet().unwrap().objects()[1];
        (
            object.x(),
            object.y(),
            object.width(),
            object.height(),
            object.rotation(),
        )
    };
    let before = frame(&model);

    press(&mut model, SelectedEvent::FlipHorizontallyPressed);
    press(&mut model, SelectedEvent::FlipVerticallyPressed);

    assert_eq!(frame(&model), before);
}

// 反転を切り替えると、保存していない変更になる。
#[test]
fn flipping_is_an_unsaved_change() {
    for event in [
        SelectedEvent::FlipHorizontallyPressed,
        SelectedEvent::FlipVerticallyPressed,
    ] {
        let mut model = model_with_three_kinds();
        written(&mut model, true);
        assert!(!model.has_unsaved_changes());

        press(&mut model, event.clone());

        assert!(model.has_unsaved_changes(), "{event:?}");
    }
}

// 複製は、元の反転を持つ。
#[test]
fn duplicate_has_the_flip_of_the_original() {
    let mut model = model_with_three_kinds();
    select(&mut model, 2);
    press(&mut model, SelectedEvent::FlipVerticallyPressed);

    model.handle(Event::DuplicatePressed { random: 5 });

    assert_eq!(flips(&model)[3], (false, true));
}

// 反転は、どの種類のオブジェクトの項目にも、真偽値の`flip_horizontal`と`flip_vertical`として、いつも保存される。
#[test]
fn flip_is_saved_in_the_manifest() {
    let mut model = model_with_three_kinds();
    select(&mut model, 0);
    press(&mut model, SelectedEvent::FlipHorizontallyPressed);
    select(&mut model, 2);
    press(&mut model, SelectedEvent::FlipVerticallyPressed);

    let manifest = manifest(&saved(&mut model));

    let saved: Vec<(Value, Value)> = manifest["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| {
            (
                object["flip_horizontal"].clone(),
                object["flip_vertical"].clone(),
            )
        })
        .collect();
    assert_eq!(
        saved,
        [
            (json!(true), json!(false)),
            (json!(false), json!(false)),
            (json!(false), json!(true)),
        ]
    );
}

// 保存した反転は、読み解いても同じである。
#[test]
fn saved_flip_is_read_back_as_it_was() {
    let mut model = model_with_three_kinds();
    select(&mut model, 1);
    press(&mut model, SelectedEvent::FlipHorizontallyPressed);
    press(&mut model, SelectedEvent::FlipVerticallyPressed);
    select(&mut model, 2);
    press(&mut model, SelectedEvent::FlipHorizontallyPressed);

    assert_eq!(
        flips_read(&saved(&mut model)),
        [(false, false), (true, true), (true, false)]
    );
}
