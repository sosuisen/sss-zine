use sss_zine_core::{Model, Object};

use super::opacity::model_with_three_kinds;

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
