use std::cmp::Ordering;

use sss_zine_core::{DropSide, Event, Model, Object, ObjectId, Selection, TextSelectedEvent};

use super::selection::model_with_images;
use super::text::add_text;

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

// 上のオブジェクトを下のオブジェクトの位置へ動かすと、そのオブジェクトがその位置に入り、間のオブジェクトは1つずつ上がる。4枚のうち、いちばん上の画像を、下から2枚目の位置へ動かす。
#[test]
fn object_moved_down_takes_the_place_and_the_objects_between_go_up() {
    let (mut model, ids) = model_with_images(4);

    model.handle(Event::ObjectReordered {
        id: ids[3],
        to: ids[1],
    });

    assert_eq!(order(&model), [ids[0], ids[3], ids[1], ids[2]]);
}

// いちばん下のオブジェクトをいちばん上の位置へ動かすと、いちばん上になり、ほかのオブジェクトはすべて1つずつ下がる。
#[test]
fn bottom_object_moved_to_the_top_end_becomes_the_top() {
    let (mut model, ids) = model_with_images(4);

    model.handle(Event::ObjectReordered {
        id: ids[0],
        to: ids[3],
    });

    assert_eq!(order(&model), [ids[1], ids[2], ids[3], ids[0]]);
}

// 画像とテキストは、同じ重ね順の中で動く。画像、テキストの順に足した後、テキストを画像の位置へ動かすと、テキストが画像の下になる。
#[test]
fn text_and_image_are_reordered_in_the_same_list() {
    let (mut model, ids) = model_with_images(1);
    let text = add_text(&mut model);

    model.handle(Event::ObjectReordered {
        id: text,
        to: ids[0],
    });

    assert_eq!(order(&model), [text, ids[0]]);
}

// オブジェクトを自分の位置へ動かしても、重ね順も選択も変わらず、エフェクトも返らない。
#[test]
fn moving_an_object_to_its_own_place_changes_nothing() {
    let (mut model, ids) = model_with_images(3);
    let before = model.sheet().unwrap().clone();

    let effects = model.handle(Event::ObjectReordered {
        id: ids[1],
        to: ids[1],
    });

    assert_eq!(effects, []);
    assert_eq!(model.sheet().unwrap(), &before);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[2]));
}

// 重ね順を変えても、エフェクトは返らない。オブジェクトの中身も変わらない。
#[test]
fn reordering_returns_no_effect_and_keeps_the_objects_as_they_are() {
    let (mut model, ids) = model_with_images(2);
    let text = add_text(&mut model);
    let before = model.sheet().unwrap().objects().to_vec();

    let effects = model.handle(Event::ObjectReordered {
        id: text,
        to: ids[0],
    });

    assert_eq!(effects, []);
    assert_eq!(
        model.sheet().unwrap().objects(),
        [before[2].clone(), before[0].clone(), before[1].clone()]
    );
}

// 重ね順を変えても、選択は変わらない。画像を選択しているときに、選択されている画像を動かしても、ほかの画像を動かしても、同じ画像が選択されている。
#[test]
fn reordering_keeps_the_selected_image() {
    let (mut model, ids) = model_with_images(3);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[2]));

    model.handle(Event::ObjectReordered {
        id: ids[2],
        to: ids[0],
    });
    assert_eq!(model.selection(), Selection::ImageSelected(ids[2]));

    model.handle(Event::ObjectReordered {
        id: ids[0],
        to: ids[1],
    });
    assert_eq!(model.selection(), Selection::ImageSelected(ids[2]));
    assert_eq!(model.selected_object().map(Object::id), Some(ids[2]));
}

// テキストを選択しているときに重ね順を変えても、同じテキストが選択されていて、変換中の文字も残る。
#[test]
fn reordering_keeps_the_selected_text_and_its_composition() {
    let (mut model, ids) = model_with_images(1);
    let text = add_text(&mut model);
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CompositionChanged("へんかん".to_owned()));

    model.handle(Event::ObjectReordered {
        id: text,
        to: ids[0],
    });

    assert_eq!(model.selection(), Selection::TextSelected(text));
    assert_eq!(model.composition(), "へんかん");
}

// 台紙の上にないオブジェクトを動かすイベントが届くと、panicする。画像が3枚ある別の台紙の、3枚目のIDを、画像が2枚の台紙に渡して確かめる。
#[test]
#[should_panic]
fn object_reordered_event_panics_for_an_object_that_is_not_on_the_sheet() {
    let (_, other_ids) = model_with_images(3);
    let (mut model, ids) = model_with_images(2);

    model.handle(Event::ObjectReordered {
        id: other_ids[2],
        to: ids[0],
    });
}

// 台紙の上にないオブジェクトの位置へ動かすイベントが届くと、panicする。画像が3枚ある別の台紙の、3枚目のIDを、画像が2枚の台紙に渡して確かめる。
#[test]
#[should_panic]
fn object_reordered_event_panics_for_a_place_that_is_not_on_the_sheet() {
    let (_, other_ids) = model_with_images(3);
    let (mut model, ids) = model_with_images(2);

    model.handle(Event::ObjectReordered {
        id: ids[0],
        to: other_ids[2],
    });
}

// 台紙が作られる前に重ね順を変えるイベントが届くと、panicする。
#[test]
#[should_panic]
fn object_reordered_event_panics_before_the_sheet_is_made() {
    let (_, other_ids) = model_with_images(2);
    let mut model = Model::new(None);

    model.handle(Event::ObjectReordered {
        id: other_ids[0],
        to: other_ids[1],
    });
}

// ドロップの側は、並べ替えの結果と合う。4枚のすべての組について、動かす前に聞いた答えが「上」なら、動かした後にそのオブジェクトは相手の上にあり、「下」なら下にある。自分自身へ動かすときは、答えはない。
#[test]
fn drop_side_agrees_with_the_order_after_the_move() {
    let (model, ids) = model_with_images(4);

    for &id in &ids {
        for &to in &ids {
            let side = model.sheet().unwrap().drop_side(id, to);
            let mut moved = model.clone();
            moved.handle(Event::ObjectReordered { id, to });
            let order = order(&moved);
            let place_of = |wanted| order.iter().position(|&object| object == wanted).unwrap();

            let expected = match place_of(id).cmp(&place_of(to)) {
                Ordering::Greater => Some(DropSide::Above),
                Ordering::Less => Some(DropSide::Below),
                Ordering::Equal => None,
            };
            assert_eq!(side, expected, "{id:?} to {to:?}");
        }
    }
}

// 台紙の上にないオブジェクトについては、ドロップの側の答えはない。画像が3枚ある別の台紙の、3枚目のIDを、画像が2枚の台紙に渡して確かめる。
#[test]
fn drop_side_is_unknown_for_an_object_that_is_not_on_the_sheet() {
    let (_, other_ids) = model_with_images(3);
    let (model, ids) = model_with_images(2);
    let sheet = model.sheet().unwrap();

    assert_eq!(sheet.drop_side(other_ids[2], ids[0]), None);
    assert_eq!(sheet.drop_side(ids[0], other_ids[2]), None);
}
