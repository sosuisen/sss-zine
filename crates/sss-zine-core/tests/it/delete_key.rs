use sss_zine_core::{Event, Model, Selection, TextSelectedEvent};
use sss_zine_document::{Object, ObjectId};

use super::drawing::{add_drawing, drawing, model_with_functions};
use super::images::model_with_sheet;
use super::saving::written;
use super::selection::model_with_images;
use super::text::{add_text, texts_of};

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

fn press_text(model: &mut Model) {
    let effects = model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::Pressed);
    assert_eq!(effects, []);
}

fn press_sheet(model: &mut Model, (x, y): (f32, f32)) {
    model.handle(Event::SheetPressed { x, y, random: 9 });
}

fn center_of(model: &Model) -> (f32, f32) {
    let text = &texts_of(model)[0];
    (
        (text.x() + text.width() / 2.) as f32,
        (text.y() + text.height() / 2.) as f32,
    )
}

// 追加されたテキスト、台紙の上で押されて選択されたテキスト、複製されたテキストには、キャレットが出ている。その間の削除のキーは、テキストのオブジェクトを消さない。
#[test]
fn added_pressed_and_duplicated_texts_show_the_caret_and_stay_at_the_delete_key() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    assert!(model.shows_text_caret());
    model.handle(Event::DeletePressed);
    assert_eq!(ids(&model), [text]);

    press_sheet(&mut model, (-10., -10.));
    assert!(!model.shows_text_caret());
    let center = center_of(&model);
    press_sheet(&mut model, center);
    assert!(model.shows_text_caret());
    model.handle(Event::DeletePressed);
    assert_eq!(ids(&model), [text]);

    model.handle(Event::ObjectClicked(text));
    model.handle(Event::DuplicatePressed { random: 5 });
    assert!(model.shows_text_caret());
    model.handle(Event::DeletePressed);
    assert_eq!(ids(&model).len(), 2);
}

// オブジェクトパネルでテキストをクリックすると、選択されたまま、キャレットが隠れる。すでに選択されていたテキストでも、クリックで選択されたテキストでも同じである。その間の削除のキーは、そのテキストのオブジェクトを消す。
#[test]
fn text_clicked_in_the_panel_hides_the_caret_and_is_removed_by_the_delete_key() {
    for was_selected in [true, false] {
        let mut model = model_with_sheet();
        let text = add_text(&mut model);
        if !was_selected {
            press_sheet(&mut model, (-10., -10.));
        }

        model.handle(Event::ObjectClicked(text));

        assert_eq!(model.selection(), Selection::TextSelected(text));
        assert!(!model.shows_text_caret(), "{was_selected}");
        model.handle(Event::DeletePressed);
        assert_eq!(ids(&model), [], "{was_selected}");
        assert_eq!(model.selection(), Selection::NoSelection);
    }
}

// キャレットが隠れているテキストの中、枠、ハンドルが押されると、キャレットが出て、削除のキーは、テキストのオブジェクトを消さなくなる。押しただけなので、台紙も保存の失敗も変わらない。
#[test]
fn pressed_text_shows_the_caret_again_and_stays_at_the_delete_key() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    model.handle(Event::ObjectClicked(text));
    written(&mut model, false);
    let before = model.sheet().unwrap().clone();

    press_text(&mut model);

    assert!(model.shows_text_caret());
    assert!(model.has_save_failed());
    model.handle(Event::DeletePressed);
    assert_eq!(model.sheet().unwrap(), &before);
}

// 台紙の上にないオブジェクトがパネルでクリックされても、選択されているテキストのキャレットは変わらない。出ていれば出たまま、隠れていれば隠れたままである。
#[test]
fn clicking_an_object_that_is_not_on_the_sheet_keeps_the_caret_as_it_was() {
    let mut model = model_with_sheet();
    let deleted = add_text(&mut model);
    add_text(&mut model);
    let text = ids(&model)[1];
    model.handle(Event::ObjectDeleted(deleted));

    model.handle(Event::ObjectClicked(deleted));
    assert!(model.shows_text_caret());

    model.handle(Event::ObjectClicked(text));
    model.handle(Event::ObjectClicked(deleted));
    assert!(!model.shows_text_caret());
}

// 画像が選択されているときと、何も選択されていないときは、テキストのキャレットは出ていない。
#[test]
fn no_text_caret_is_shown_unless_a_text_is_selected() {
    assert!(!model_with_images(1).0.shows_text_caret());
    assert!(!model_with_sheet().shows_text_caret());
}

// 選択されているテキストが非表示になると、キャレットは出ていない。その間の削除のキーは、テキストのオブジェクトを消す。表示に戻すと、キャレットがまた出る。
#[test]
fn text_hidden_by_its_eye_button_shows_no_caret_and_is_removed_by_the_delete_key() {
    let mut model = model_with_sheet();
    let id = add_text(&mut model);
    model.handle(Event::VisibilityChanged { id, visible: false });
    assert!(!model.shows_text_caret());
    model.handle(Event::VisibilityChanged { id, visible: true });
    assert!(model.shows_text_caret());
    model.handle(Event::VisibilityChanged { id, visible: false });

    model.handle(Event::DeletePressed);

    assert_eq!(ids(&model), []);
}
