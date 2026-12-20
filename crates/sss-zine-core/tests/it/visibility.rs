use serde_json::{Value, json};
use sss_zine_core::{Event, Model, SelectedEvent, Selection};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Object, ObjectId, ReadZineError, read_zine};

use super::images::{drop_at, images_of, model_with_sheet, png};
use super::opacity::{file_with_looks, model_with_three_kinds};
use super::saving::{manifest, saved};

fn visibilities(model: &Model) -> Vec<bool> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(Object::is_visible)
        .collect()
}

// 追加したオブジェクトは、描画、画像、テキストのどれも表示されている。
#[test]
fn added_objects_of_every_kind_are_visible() {
    let model = model_with_three_kinds();

    assert_eq!(visibilities(&model), [true, true, true]);
}

// 目のボタンで非表示にすると、そのオブジェクトだけが非表示になり、選択は変わらない。3つのうち、選択されていない真ん中を非表示にする。
#[test]
fn hiding_an_object_hides_only_it_and_keeps_the_selection() {
    let mut model = model_with_three_kinds();
    let selection = model.selection();
    let id = model.sheet().unwrap().objects()[1].id();

    let effects = model.handle(Event::VisibilityChanged { id, visible: false });

    assert_eq!(effects, []);
    assert_eq!(visibilities(&model), [true, false, true]);
    assert_eq!(model.selection(), selection);
}

// 台紙が作られる前に表示を切り替えるイベントが届くと、panicする。
#[test]
#[should_panic(expected = "VisibilityChanged must not arrive before the sheet is made")]
fn visibility_changed_event_panics_before_the_sheet_is_made() {
    let id = model_with_three_kinds().sheet().unwrap().objects()[0].id();
    let mut model = Model::new(None);

    model.handle(Event::VisibilityChanged { id, visible: false });
}

// 台紙の上にないオブジェクトの表示を切り替えるイベントは、何もしない。画面の描き直しが遅れると、削除したオブジェクトの目のボタンが押されることがある。台紙も保存の失敗も変わらない。
#[test]
fn changing_the_visibility_of_an_object_that_is_not_on_the_sheet_does_nothing() {
    let mut model = model_with_three_kinds();
    let id = model.sheet().unwrap().objects()[0].id();
    model.handle(Event::ObjectDeleted(id));
    super::saving::written(&mut model, false);
    let sheet = model.sheet().unwrap().clone();

    let effects = model.handle(Event::VisibilityChanged { id, visible: false });

    assert_eq!(effects, []);
    assert_eq!(model.sheet().unwrap(), &sheet);
    assert!(model.has_save_failed());
}

fn model_with_two_images_on_one_place() -> (Model, Vec<ObjectId>) {
    let mut model = model_with_sheet();
    let file = png("sample.png", 20, 10);
    drop_at(&mut model, &file, 100., 100.);
    drop_at(&mut model, &file, 100., 100.);
    let ids = images_of(&model).iter().map(|image| image.id()).collect();
    (model, ids)
}

// 非表示のオブジェクトは、台紙の上で押しても選ばれない。その下の表示されているオブジェクトが選ばれる。同じ場所の2枚のうち、上の1枚を非表示にし、選択を外してから押す。
#[test]
fn pressing_a_hidden_object_selects_the_visible_object_under_it() {
    let (mut model, ids) = model_with_two_images_on_one_place();
    model.handle(Event::VisibilityChanged {
        id: ids[1],
        visible: false,
    });
    model.handle(Event::ObjectClicked(ids[0]));
    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::DeselectPressed);

    model.handle(Event::SheetPressed {
        x: 100.,
        y: 100.,
        random: 9,
    });

    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
}

// 選択されている非表示のオブジェクトは、台紙の上で押しても選択が保たれる。選択の枠が出ているので、そのまま動かせる。
#[test]
fn pressing_the_selected_hidden_object_keeps_the_selection() {
    let (mut model, ids) = model_with_two_images_on_one_place();
    model.handle(Event::VisibilityChanged {
        id: ids[1],
        visible: false,
    });
    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));

    model.handle(Event::SheetPressed {
        x: 100.,
        y: 100.,
        random: 9,
    });

    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));
}

// 非表示のオブジェクトを複製すると、複製も非表示である。
#[test]
fn copy_of_a_hidden_object_is_hidden() {
    let (mut model, ids) = model_with_two_images_on_one_place();
    model.handle(Event::VisibilityChanged {
        id: ids[1],
        visible: false,
    });

    model.handle(Event::DuplicatePressed { random: 5 });

    assert_eq!(visibilities(&model), [true, false, false]);
}

// 表示と非表示は、どの種類のオブジェクトの項目にも、`visible`として保存される。
#[test]
fn visibility_is_saved_in_the_manifest() {
    let mut model = model_with_three_kinds();
    let id = model.sheet().unwrap().objects()[1].id();
    model.handle(Event::VisibilityChanged { id, visible: false });

    let manifest = manifest(&saved(&mut model));

    let saved: Vec<Value> = manifest["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["visible"].clone())
        .collect();
    assert_eq!(saved, [json!(true), json!(false), json!(true)]);
}

fn visibilities_read(file: &[u8]) -> Vec<bool> {
    read_zine(file, MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .iter()
        .map(Object::is_visible)
        .collect()
}

// 保存した表示と非表示は、読み解いても同じである。
#[test]
fn saved_visibility_is_read_back_as_it_was() {
    let mut model = model_with_three_kinds();
    let id = model.sheet().unwrap().objects()[2].id();
    model.handle(Event::VisibilityChanged { id, visible: false });

    assert_eq!(visibilities_read(&saved(&mut model)), [true, true, false]);
}

// `visible`を省いたときと`null`のときは、表示として読む。
#[test]
fn omitted_or_null_visibility_is_read_as_visible() {
    let file = file_with_looks("visible", [None, Some(Value::Null), Some(json!(false))]);

    assert_eq!(visibilities_read(&file), [true, true, false]);
}

// `visible`が真偽値でないファイルは、読み解けない。
#[test]
fn file_with_a_visibility_that_is_not_a_boolean_is_refused() {
    for visible in [json!(0), json!("false")] {
        let file = file_with_looks("visible", [Some(visible.clone()), None, None]);

        assert_eq!(
            read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
            ReadZineError::Invalid,
            "{visible}"
        );
    }
}

// 表示を切り替えると、保存していない変更になる。
#[test]
fn changed_visibility_is_an_unsaved_change() {
    let mut model = model_with_three_kinds();
    super::saving::written(&mut model, true);
    let id = model.sheet().unwrap().objects()[0].id();

    model.handle(Event::VisibilityChanged { id, visible: false });

    assert!(model.has_unsaved_changes());
}
