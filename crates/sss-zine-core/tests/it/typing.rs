use sss_zine_core::{Event, Model, ObjectId, Selection, TextSelectedEvent};
use tempfile::TempDir;

use super::images::{drop_at, model_with_sheet, png};
use super::text::{add_text, texts_of};

fn text_of(model: &Model, id: ObjectId) -> String {
    texts_of(model)
        .iter()
        .find(|text| text.id() == id)
        .unwrap()
        .text()
        .to_owned()
}

fn send(model: &mut Model, event: TextSelectedEvent) {
    model.selected_text_mut().unwrap().handle(event);
}

fn typed(characters: &str) -> TextSelectedEvent {
    TextSelectedEvent::CharactersTyped(characters.to_owned())
}

fn composing(characters: &str) -> TextSelectedEvent {
    TextSelectedEvent::CompositionChanged(characters.to_owned())
}

// テキストだけに送れるイベントの窓口は、テキストを選択しているときだけ取り出せる。選択なしのときと、画像を選択しているときは、取り出せない。
#[test]
fn selected_text_is_handed_out_only_while_a_text_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    assert!(model.selected_text_mut().is_none());

    add_text(&mut model);
    assert!(model.selected_text_mut().is_some());

    drop_at(
        &mut model,
        &png(dir.path(), "sample.png", 10, 10),
        500.,
        400.,
    );
    assert!(matches!(model.selection(), Selection::ImageSelected(_)));
    assert!(model.selected_text_mut().is_none());
}

// 打たれた文字は、選択されているテキストの末尾に足される。
#[test]
fn typed_characters_are_added_to_the_end_of_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);

    send(&mut model, typed("a"));
    send(&mut model, typed("あ"));

    assert_eq!(text_of(&model, text), "テキストaあ");
}

// 日本語入力で確定した文字は、何文字でも、まとめて末尾に足される。
#[test]
fn several_characters_typed_at_once_are_all_added() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);

    send(&mut model, typed("日本語"));

    assert_eq!(text_of(&model, text), "テキスト日本語");
}

// 文字が打たれても、選択されていないテキストは変わらない。選択も変わらない。
#[test]
fn typing_changes_only_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let first = add_text(&mut model);
    let second = add_text(&mut model);
    model.handle(Event::ObjectClicked(first));

    send(&mut model, typed("あ"));

    assert_eq!(text_of(&model, first), "テキストあ");
    assert_eq!(text_of(&model, second), "テキスト");
    assert_eq!(model.selection(), Selection::TextSelected(first));
}

// Backspaceが押されると、末尾の1文字が消える。日本語の1文字も、1文字として消える。
#[test]
fn backspace_removes_the_last_character() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);

    send(&mut model, TextSelectedEvent::BackspacePressed);
    assert_eq!(text_of(&model, text), "テキス");

    send(&mut model, typed("ab"));
    send(&mut model, TextSelectedEvent::BackspacePressed);
    assert_eq!(text_of(&model, text), "テキスa");
}

// 文字がないテキストでBackspaceが押されても、何も変わらない。
#[test]
fn backspace_does_nothing_on_an_empty_text() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);
    for _ in 0..4 {
        send(&mut model, TextSelectedEvent::BackspacePressed);
    }
    assert_eq!(text_of(&model, text), "");

    send(&mut model, TextSelectedEvent::BackspacePressed);

    assert_eq!(text_of(&model, text), "");
    assert_eq!(model.selection(), Selection::TextSelected(text));
}

// Enterが押されると、末尾に改行が足される。
#[test]
fn enter_adds_a_line_break_to_the_end() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);

    send(&mut model, TextSelectedEvent::EnterPressed);
    send(&mut model, typed("2行目"));

    assert_eq!(text_of(&model, text), "テキスト\n2行目");
}

// 変換中の文字は、最初は空である。
#[test]
fn composition_is_empty_at_first() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    assert_eq!(model.composition(), "");

    add_text(&mut model);

    assert_eq!(model.composition(), "");
}

// 日本語入力の変換中の文字は、モデルが覚える。テキストの文字には、まだ入らない。
#[test]
fn composition_is_kept_apart_from_the_text() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);

    send(&mut model, composing("に"));
    send(&mut model, composing("にほ"));

    assert_eq!(model.composition(), "にほ");
    assert_eq!(text_of(&model, text), "テキスト");
}

// 変換が終わると、変換中の文字は空になり、確定した文字がテキストに足される。Windowsは、確定の前に、空の変換中の文字を送る。
#[test]
fn committed_characters_are_added_after_the_composition_ends() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);
    send(&mut model, composing("にほん"));

    send(&mut model, composing(""));
    send(&mut model, typed("日本"));

    assert_eq!(model.composition(), "");
    assert_eq!(text_of(&model, text), "テキスト日本");
}

// 変換中にBackspaceやEnterが届いても、テキストは変わらない。変換中の文字も変わらない。そのキーは、日本語入力が使う。
#[test]
fn backspace_and_enter_do_nothing_while_composing() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);
    send(&mut model, composing("にほ"));

    send(&mut model, TextSelectedEvent::BackspacePressed);
    send(&mut model, TextSelectedEvent::EnterPressed);

    assert_eq!(text_of(&model, text), "テキスト");
    assert_eq!(model.composition(), "にほ");
}

// ほかのオブジェクトが選択されると、変換中の文字は捨てられる。
#[test]
fn composition_is_dropped_when_another_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let first = add_text(&mut model);
    add_text(&mut model);

    send(&mut model, composing("にほ"));
    model.handle(Event::ObjectClicked(first));
    assert_eq!(model.composition(), "");

    send(&mut model, composing("にほ"));
    model.handle(Event::AddTextPressed);
    assert_eq!(model.composition(), "");

    send(&mut model, composing("にほ"));
    drop_at(
        &mut model,
        &png(dir.path(), "sample.png", 10, 10),
        500.,
        400.,
    );
    assert_eq!(model.composition(), "");
}

// 選択されているテキストをもう一度クリックしても、変換中の文字は残る。
#[test]
fn composition_stays_when_the_selected_text_is_clicked_again() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);
    send(&mut model, composing("にほ"));

    model.handle(Event::ObjectClicked(text));

    assert_eq!(model.composition(), "にほ");
}
