use std::path::PathBuf;

use sss_zine_core::{Event, Model, Object, ObjectId, Selection, TextSelectedEvent};

use super::images::model_with_sheet;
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

// 選択されていないオブジェクトを削除しても、ほかのオブジェクトの選択は残る。
#[test]
fn deleting_an_unselected_object_keeps_the_selection() {
    let (mut model, ids) = model_with_images(3);
    model.handle(Event::ObjectClicked(ids[1]));

    model.handle(Event::ObjectDeleted(ids[0]));

    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));
}

// 変換中の文字のある、選択中のテキストオブジェクトを削除すると、変換中の文字も消える。
#[test]
fn deleting_the_selected_text_drops_its_composition() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    compose(&mut model, "にほ");

    model.handle(Event::ObjectDeleted(text));

    assert_eq!(model.composition(), "");
}

// ほかのオブジェクトを削除しても、選択中のテキストオブジェクトの変換中の文字は残る。
#[test]
fn deleting_another_object_keeps_the_composition() {
    let (mut model, ids) = model_with_images(1);
    add_text(&mut model);
    compose(&mut model, "にほ");

    model.handle(Event::ObjectDeleted(ids[0]));

    assert_eq!(model.composition(), "にほ");
}

// 台紙の上にないオブジェクトを削除するイベントが届くと、panicする。画像が2枚ある別の台紙の、2枚目のIDを、画像が1枚の台紙に渡して確かめる。
#[test]
#[should_panic(expected = "ObjectDeleted must name an object on the sheet")]
fn object_deleted_event_panics_for_an_object_that_is_not_on_the_sheet() {
    let (_, other_ids) = model_with_images(2);
    let (mut model, _) = model_with_images(1);

    model.handle(Event::ObjectDeleted(other_ids[1]));
}

// 台紙が作られる前にオブジェクトを削除するイベントが届くと、panicする。
#[test]
#[should_panic(expected = "ObjectDeleted must not arrive before the sheet is made")]
fn object_deleted_event_panics_before_the_sheet_is_made() {
    let (_, other_ids) = model_with_images(1);
    let mut model = Model::new(None);

    model.handle(Event::ObjectDeleted(other_ids[0]));
}

fn compose(model: &mut Model, characters: &str) {
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CompositionChanged(characters.to_owned()));
}
