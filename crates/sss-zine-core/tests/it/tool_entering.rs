use sss_zine_core::{
    Effect, Event, FontSize, Model, ResizeHandle, SelectedEvent, Selection, SheetSize,
    TextSelectedEvent,
};

use super::images::model_with_sheet;
use super::saving::written;
use super::text::{add_text, texts_of};

pub(super) fn enter_tool_field(model: &mut Model) -> Vec<Effect> {
    send(model, TextSelectedEvent::ToolFieldEntered)
}

fn leave_tool_field(model: &mut Model) -> Vec<Effect> {
    send(model, TextSelectedEvent::ToolFieldLeft)
}

fn send(model: &mut Model, event: TextSelectedEvent) -> Vec<Effect> {
    model.selected_text_mut().unwrap().handle(event)
}

// テキストオブジェクトを追加した直後は、「テキストを編集中」である。
#[test]
fn added_text_is_being_edited() {
    let mut model = model_with_sheet();

    let text = add_text(&mut model);

    assert_eq!(model.selection(), Selection::TextEditing(text));
}

// 道具の欄が押されると、「テキストの道具を入力中」になる。選択されているテキストオブジェクトは同じである。台紙は変わらない。
#[test]
fn entering_a_tool_field_starts_entering_in_the_tool() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    let sheet = model.sheet().cloned();

    enter_tool_field(&mut model);

    assert_eq!(model.selection(), Selection::TextToolEntering(text));
    assert_eq!(
        model.selected_object().map(|object| object.id()),
        Some(text)
    );
    assert_eq!(model.sheet().cloned(), sheet);
}

// 道具の欄から離れると、「テキストを編集中」に戻る。
#[test]
fn leaving_the_tool_fields_goes_back_to_editing() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    enter_tool_field(&mut model);

    leave_tool_field(&mut model);

    assert_eq!(model.selection(), Selection::TextEditing(text));
}

// 「道具を入力中」に道具の欄が押されても、「編集中」に道具の欄から離れても、状態も台紙も変わらず、エフェクトも返らない。
#[test]
fn entering_again_and_leaving_while_editing_change_nothing() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    let sheet = model.sheet().cloned();

    assert_eq!(leave_tool_field(&mut model), []);
    assert_eq!(model.selection(), Selection::TextEditing(text));

    enter_tool_field(&mut model);
    assert_eq!(enter_tool_field(&mut model), []);
    assert_eq!(model.selection(), Selection::TextToolEntering(text));
    assert_eq!(model.sheet().cloned(), sheet);
}

// 道具の欄を押すことと、離れることは、エフェクトを返さない。
#[test]
fn entering_and_leaving_a_tool_field_return_no_effect() {
    let mut model = model_with_sheet();
    add_text(&mut model);

    assert_eq!(enter_tool_field(&mut model), []);
    assert_eq!(leave_tool_field(&mut model), []);
}

// 「道具を入力中」に新しい台紙にすると、選択はなくなる。
#[test]
fn new_sheet_while_entering_in_a_tool_clears_the_selection() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    enter_tool_field(&mut model);

    model.handle(Event::NewSheetSizeChosen(SheetSize::new(300, 200).unwrap()));

    assert_eq!(model.selection(), Selection::NoSelection);
}

// 道具の欄を押すことと、離れることは、描き手の操作に数えない。保存の失敗は消えない。
#[test]
fn entering_and_leaving_a_tool_field_are_not_operations_of_the_artist() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    written(&mut model, false);
    assert!(model.has_save_failed());

    enter_tool_field(&mut model);
    assert!(model.has_save_failed());

    leave_tool_field(&mut model);
    assert!(model.has_save_failed());
}

// 「道具を入力中」に文字が変わったことが届くのは、契約の違反である。
#[test]
#[should_panic(expected = "contract")]
fn changed_text_must_not_arrive_while_entering_in_a_tool() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    enter_tool_field(&mut model);

    send(&mut model, TextSelectedEvent::TextChanged("40".to_owned()));
}

// 「道具を入力中」でも、文字の見た目の変更、リサイズ、移動は届いてよい。状態は「道具を入力中」のままである。
#[test]
fn format_resize_and_move_arrive_while_entering_in_a_tool() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    enter_tool_field(&mut model);

    send(
        &mut model,
        TextSelectedEvent::FontSizeChanged(FontSize::parse("40").unwrap()),
    );
    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::Dragged { x: 10., y: 20. });
    send(
        &mut model,
        TextSelectedEvent::Resized {
            handle: ResizeHandle::Right,
            x: 900.,
            y: 0.,
        },
    );

    let object = &texts_of(&model)[0];
    assert_eq!((object.font_size(), object.x(), object.y()), (40, 10, 20));
    assert_eq!(object.x() + object.width() as i32, 900);
    assert_eq!(object.text(), "テキスト");
    assert_eq!(model.selection(), Selection::TextToolEntering(text));
}

// 「道具を入力中」に、選択されているテキストオブジェクトをパネルでクリックしても、状態は変わらない。別のテキストオブジェクトをクリックすると、そのテキストの「編集中」になる。
#[test]
fn clicking_objects_while_entering_in_a_tool() {
    let mut model = model_with_sheet();
    let first = add_text(&mut model);
    let second = add_text(&mut model);
    enter_tool_field(&mut model);

    model.handle(Event::ObjectClicked(second));
    assert_eq!(model.selection(), Selection::TextToolEntering(second));

    model.handle(Event::ObjectClicked(first));
    assert_eq!(model.selection(), Selection::TextEditing(first));
}

// 「道具を入力中」に、選択を解除するか、選択されているテキストオブジェクトを削除すると、「選択なし」になる。
#[test]
fn deselecting_and_deleting_while_entering_in_a_tool_leave_no_selection() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    enter_tool_field(&mut model);
    let mut deleted = model.clone();

    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::DeselectPressed);
    deleted.handle(Event::ObjectDeleted(text));

    assert_eq!(model.selection(), Selection::NoSelection);
    assert_eq!(deleted.selection(), Selection::NoSelection);
}
