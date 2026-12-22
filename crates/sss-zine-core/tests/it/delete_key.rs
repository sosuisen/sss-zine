use sss_zine_core::{Event, Model, Selection};
use sss_zine_document::{Object, ObjectId};

use super::drawing::{add_drawing, drawing, model_with_functions};
use super::saving::written;
use super::selection::model_with_images;

fn ids(model: &Model) -> Vec<ObjectId> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(Object::id)
        .collect()
}

// 画像が選択されているときに削除のキーが押されると、その画像だけが台紙から消え、選択が外れる。エフェクトは返らない。
#[test]
fn delete_key_removes_the_selected_image_and_clears_the_selection() {
    let (mut model, images) = model_with_images(3);
    model.handle(Event::ObjectClicked(images[1]));

    let effects = model.handle(Event::DeletePressed);

    assert_eq!(effects, []);
    assert_eq!(ids(&model), [images[0], images[2]]);
    assert_eq!(model.selection(), Selection::NoSelection);
}

// 描画オブジェクトが選択されているときに削除のキーが押されると、その描画オブジェクトが台紙から消え、選択が外れる。
#[test]
fn delete_key_removes_the_selected_drawing_and_clears_the_selection() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(20., 10.));
    assert_eq!(model.selection(), Selection::DrawingSelected(added.id()));

    model.handle(Event::DeletePressed);

    assert_eq!(ids(&model), []);
    assert_eq!(model.selection(), Selection::NoSelection);
}

// 削除のキーが続けて押されても、消えるのは、選択されていた1つだけである。何も選択されていないときの削除のキーは、台紙も保存の失敗も変えない。
#[test]
fn delete_key_without_a_selection_does_nothing() {
    let (mut model, images) = model_with_images(2);
    model.handle(Event::DeletePressed);
    written(&mut model, false);

    let effects = model.handle(Event::DeletePressed);

    assert_eq!(effects, []);
    assert_eq!(ids(&model), [images[0]]);
    assert!(model.has_save_failed());
}

// 台紙が作られる前に削除のキーが押されても、何も起きない。
#[test]
fn delete_key_before_the_sheet_is_made_does_nothing() {
    let mut model = Model::new(None);

    assert_eq!(model.handle(Event::DeletePressed), []);
    assert!(model.sheet().is_none());
}
