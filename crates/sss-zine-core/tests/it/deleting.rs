use std::path::PathBuf;

use sss_zine_core::{Event, Model, Object, ObjectId, Selection};

use super::selection::model_with_images;

fn order(model: &Model) -> Vec<ObjectId> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(Object::id)
        .collect()
}

// オブジェクトを削除すると、台紙から消え、残りのオブジェクトの重ね順は変わらない。4枚のうち、下から2枚目を削除する。
#[test]
fn deleted_object_leaves_the_sheet_and_the_others_keep_their_order() {
    let (mut model, ids) = model_with_images(4);

    let effects = model.handle(Event::ObjectDeleted(ids[1]));

    assert_eq!(effects, []);
    assert_eq!(order(&model), [ids[0], ids[2], ids[3]]);
}

// 選択されているオブジェクトを削除すると、選択が外れる。
#[test]
fn deleting_the_selected_object_clears_the_selection() {
    let (mut model, ids) = model_with_images(2);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));

    model.handle(Event::ObjectDeleted(ids[1]));

    assert_eq!(model.selection(), Selection::NoSelection);
    assert!(model.selected_object().is_none());
}

// 削除は描き手の操作なので、保存の失敗が消える。
#[test]
fn deleting_an_object_clears_the_save_failure() {
    let (mut model, ids) = model_with_images(2);
    model.handle(Event::SaveFileWritten {
        path: PathBuf::from("sample.zine"),
        succeeded: false,
    });
    assert!(model.has_save_failed());

    model.handle(Event::ObjectDeleted(ids[0]));

    assert!(!model.has_save_failed());
}
