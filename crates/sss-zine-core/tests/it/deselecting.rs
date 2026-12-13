use sss_zine_core::{Model, SelectedEvent, Selection, TextSelectedEvent};

use super::images::{images_of, model_with_sheet};
use super::saving::type_text;
use super::selection::model_with_images;
use super::text::{add_text, texts_of};

fn deselect(model: &mut Model) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::DeselectPressed);
}

// 選択解除ボタンを押すと、選択は「選択なし」になる。台紙の上の画像は変わらない。
#[test]
fn deselect_button_clears_the_selection_of_an_image() {
    let (mut model, _) = model_with_images(2);
    let before = images_of(&model).to_vec();

    deselect(&mut model);

    assert_eq!(model.selection(), Selection::NoSelection);
    assert_eq!(images_of(&model), before);
    assert!(model.selected_mut().is_none());
}

// テキストオブジェクトを選択しているときに選択解除ボタンを押すと、選択は「選択なし」になる。変換中の文字は、確定されずに捨てられる。
#[test]
fn deselect_button_drops_the_composition_of_the_selected_text() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    type_text(&mut model, "sample");
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CompositionChanged("あ".to_owned()));

    deselect(&mut model);

    assert_eq!(model.selection(), Selection::NoSelection);
    assert_eq!(model.composition(), "");
    assert_eq!(texts_of(&model)[0].text(), "sample");
}
