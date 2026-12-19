use sss_zine_core::{Event, Model, Object};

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
