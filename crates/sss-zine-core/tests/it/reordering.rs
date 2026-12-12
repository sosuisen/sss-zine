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

// 下のオブジェクトを上のオブジェクトの位置へ動かすと、そのオブジェクトがその位置に入り、間のオブジェクトは1つずつ下がる。4枚のうち、いちばん下の画像を、下から3枚目の位置へ動かす。
#[test]
fn object_moved_up_takes_the_place_and_the_objects_between_go_down() {
    let (mut model, ids) = model_with_images(4);

    model.handle(Event::ObjectReordered {
        id: ids[0],
        to: ids[2],
    });

    assert_eq!(order(&model), [ids[1], ids[2], ids[0], ids[3]]);
}
