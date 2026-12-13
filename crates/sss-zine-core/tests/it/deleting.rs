use sss_zine_core::{Event, Model, Object, ObjectId};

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
