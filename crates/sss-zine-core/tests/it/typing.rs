use sss_zine_core::{Event, Model, Selection, TextSelectedEvent};
use sss_zine_document::ObjectId;

use super::images::{drop_at, model_with_sheet, png};
use super::saving::written;
use super::text::{add_text, texts_of};

fn text_of(model: &Model, id: ObjectId) -> String {
    texts_of(model)
        .iter()
        .find(|text| text.id() == id)
        .unwrap()
        .text()
        .to_owned()
}

fn change_to(model: &mut Model, text: &str) {
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::TextChanged(text.to_owned()));
}

// テキストだけに送れるイベントの窓口は、テキストを選択しているときだけ取り出せる。選択なしのときと、画像を選択しているときは、取り出せない。
#[test]
fn selected_text_is_handed_out_only_while_a_text_is_selected() {
    let mut model = model_with_sheet();
    assert!(model.selected_text_mut().is_none());

    add_text(&mut model);
    assert!(model.selected_text_mut().is_some());

    drop_at(&mut model, &png("sample.png", 10, 10), 500., 400.);
    assert!(matches!(model.selection(), Selection::ImageSelected(_)));
    assert!(model.selected_text_mut().is_none());
}

// 文字が変わったことが届くと、選択されているテキストオブジェクトの文字は、届いた文字の全体に置き換わる。途中の文字の変更も、改行も、日本語も、そのまま入る。
#[test]
fn changed_text_replaces_the_text_of_the_selected_text() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);

    change_to(&mut model, "テaキスト\n2行目");

    assert_eq!(text_of(&model, text), "テaキスト\n2行目");
}

// 文字は、空にもできる。
#[test]
fn text_can_be_changed_to_nothing() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);

    change_to(&mut model, "");

    assert_eq!(text_of(&model, text), "");
    assert_eq!(model.selection(), Selection::TextSelected(text));
}

// 文字が変わっても、選択されていないテキストオブジェクトは変わらない。選択も変わらない。
#[test]
fn changed_text_changes_only_the_selected_text() {
    let mut model = model_with_sheet();
    let first = add_text(&mut model);
    let second = add_text(&mut model);

    change_to(&mut model, "い");

    assert_eq!(text_of(&model, first), "テキスト");
    assert_eq!(text_of(&model, second), "い");
    assert_eq!(model.selection(), Selection::TextSelected(second));

    model.handle(Event::ObjectClicked(first));
    change_to(&mut model, "あ");

    assert_eq!(text_of(&model, first), "あ");
    assert_eq!(text_of(&model, second), "い");
    assert_eq!(model.selection(), Selection::TextSelected(first));
}

// 今と同じ文字が届いても、描き手の操作として数えず、保存の失敗は消えない。
#[test]
fn same_text_keeps_the_save_failure() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    written(&mut model, false);

    change_to(&mut model, "テキスト");

    assert!(model.has_save_failed());
    change_to(&mut model, "テキスト!");
    assert!(!model.has_save_failed());
}
