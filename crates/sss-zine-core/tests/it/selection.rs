use std::path::PathBuf;

use sss_zine_core::{Event, Model, Object, ObjectId, Selection, TextSelectedEvent};

use super::images::{drop_at, images_of, model_with_sheet, png};

pub(super) fn model_with_images(count: usize) -> (Model, Vec<ObjectId>) {
    let mut model = model_with_sheet();
    let file = png("sample.png", 20, 10);
    for _ in 0..count {
        drop_at(&mut model, &file, 500., 400.);
    }
    let ids = images_of(&model).iter().map(|image| image.id()).collect();
    (model, ids)
}

// オブジェクトパネルで画像をクリックすると、その画像が選択される。2枚の画像をドロップした後は、2枚目が選択されている。1枚目をクリックすると、選択は1枚目に替わる。
#[test]
fn clicked_image_is_selected() {
    let (mut model, ids) = model_with_images(2);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));

    model.handle(Event::ObjectClicked(ids[0]));

    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
}

// すでに選択されている画像をクリックしても、選択も、台紙の上の画像も変わらない。
#[test]
fn clicking_the_selected_image_changes_nothing() {
    let (mut model, ids) = model_with_images(2);
    let before = images_of(&model).to_vec();

    let effects = model.handle(Event::ObjectClicked(ids[1]));

    assert_eq!(effects, []);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));
    assert_eq!(images_of(&model), before);
}

// クリックしても、画像の重ね順は変わらない。
#[test]
fn clicking_an_image_keeps_the_stacking_order() {
    let (mut model, ids) = model_with_images(3);

    model.handle(Event::ObjectClicked(ids[0]));

    let after: Vec<ObjectId> = images_of(&model).iter().map(|image| image.id()).collect();
    assert_eq!(after, ids);
}

// 台紙の上にないオブジェクトをクリックするイベントは、何もしない。画面の描き直しが遅れると、削除したオブジェクトの項目が、クリックされることがある。選択も、変換中の文字も、保存の失敗も変わらず、エフェクトも返らない。
#[test]
fn clicking_an_object_that_is_not_on_the_sheet_does_nothing() {
    let mut model = model_with_sheet();
    model.handle(Event::AddTextPressed);
    let deleted = model.sheet().unwrap().objects()[0].id();
    model.handle(Event::AddTextPressed);
    let text = model.sheet().unwrap().objects()[1].id();
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CompositionChanged("にほ".to_owned()));
    model.handle(Event::ObjectDeleted(deleted));
    model.handle(Event::SaveFileWritten {
        path: PathBuf::from("sample.zine"),
        succeeded: false,
    });

    let effects = model.handle(Event::ObjectClicked(deleted));

    assert_eq!(effects, []);
    assert_eq!(model.selection(), Selection::TextSelected(text));
    assert_eq!(model.composition(), "にほ");
    assert!(model.has_save_failed());
}

// 台紙が作られる前にオブジェクトをクリックするイベントが届くと、panicする。
#[test]
#[should_panic]
fn object_clicked_event_panics_before_the_sheet_is_made() {
    let (_, other_ids) = model_with_images(1);
    let mut model = Model::new(None);

    model.handle(Event::ObjectClicked(other_ids[0]));
}

// 選択されている画像を、モデルから読める。2枚をドロップした後は2枚目で、1枚目をクリックした後は1枚目である。
#[test]
fn selected_image_is_the_image_that_the_selection_names() {
    let (mut model, ids) = model_with_images(2);
    assert_eq!(model.selected_object().map(Object::id), Some(ids[1]));

    model.handle(Event::ObjectClicked(ids[0]));

    assert_eq!(model.selected_object().map(Object::id), Some(ids[0]));
}

// 何も選択されていないときは、選択されている画像はない。台紙を作る前と、台紙を作った直後で確かめる。
#[test]
fn no_image_is_selected_while_nothing_is_selected() {
    assert!(Model::new(None).selected_object().is_none());
    assert!(model_with_sheet().selected_object().is_none());
}
