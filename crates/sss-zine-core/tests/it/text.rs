use sss_zine_core::{
    Event, Model, Object, ObjectId, SelectedEvent, Selection, SheetSize, TextObject,
    TextSelectedEvent,
};
use tempfile::TempDir;

use super::images::{drop_at, model_with_sheet, png};

pub(super) fn texts_of(model: &Model) -> Vec<TextObject> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .filter_map(Object::as_text)
        .cloned()
        .collect()
}

pub(super) fn add_text(model: &mut Model) -> ObjectId {
    model.handle(Event::AddTextPressed);
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CharactersTyped("テキスト".to_owned()));
    model.sheet().unwrap().objects().last().unwrap().id()
}

// テキストを追加するボタンが押されると、文字のないテキストのオブジェクトが、台紙に足される。
#[test]
fn pressing_the_add_text_button_adds_a_text_object_to_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());

    model.handle(Event::AddTextPressed);

    let objects = model.sheet().unwrap().objects();
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].as_text().unwrap().text(), "");
    assert!(objects[0].as_image().is_none());
}

// 足されたテキストは、幅400px、高さ100pxの枠を持ち、枠の中心が台紙の中心に来る。
#[test]
fn added_text_has_a_frame_of_400_by_100_at_the_center_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());

    model.handle(Event::AddTextPressed);

    let text = &texts_of(&model)[0];
    assert_eq!((text.width(), text.height()), (400, 100));
    assert_eq!((text.x(), text.y()), (300, 350));
}

// 台紙が枠より小さいとき、足されたテキストの枠は、台紙からはみ出して中央に置かれる。
#[test]
fn added_text_is_centered_on_a_sheet_smaller_than_the_frame() {
    let dir = TempDir::new().unwrap();
    let mut model = Model::new(dir.path());
    model.handle(Event::SheetSizeChosen(SheetSize::new(200, 50).unwrap()));

    model.handle(Event::AddTextPressed);

    let text = &texts_of(&model)[0];
    assert_eq!((text.x(), text.y()), (-100, -25));
}

// 足されたテキストのフォントサイズは、32pxである。
#[test]
fn added_text_has_a_font_size_of_32() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());

    model.handle(Event::AddTextPressed);

    assert_eq!(texts_of(&model)[0].font_size(), 32);
}

// 足されたテキストは、重ね順の一番上に置かれる。画像とテキストは、同じ1つのリストに並ぶ。
#[test]
fn added_text_goes_to_the_top_of_the_one_list_of_objects() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 20, 10);

    drop_at(&mut model, &file, 500., 400.);
    let first_text = add_text(&mut model);
    drop_at(&mut model, &file, 500., 400.);
    let second_text = add_text(&mut model);

    let objects = model.sheet().unwrap().objects();
    let kinds: Vec<bool> = objects
        .iter()
        .map(|object| object.as_text().is_some())
        .collect();
    assert_eq!(kinds, [false, true, false, true]);
    assert_eq!(objects[1].id(), first_text);
    assert_eq!(objects[3].id(), second_text);
    assert_ne!(first_text, second_text);
}

// 足されたテキストが選択される。元の状態は問わない。
#[test]
fn added_text_is_selected_from_any_state() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 20, 10);

    let first = add_text(&mut model);
    assert_eq!(model.selection(), Selection::TextSelected(first));

    let second = add_text(&mut model);
    assert_eq!(model.selection(), Selection::TextSelected(second));

    drop_at(&mut model, &file, 500., 400.);
    let third = add_text(&mut model);
    assert_eq!(model.selection(), Selection::TextSelected(third));
}

// パネルでクリックされたオブジェクトの種類で、選択の状態が決まる。
#[test]
fn clicked_object_is_selected_as_its_kind() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 20, 10);
    let text = add_text(&mut model);
    drop_at(&mut model, &file, 500., 400.);
    let image = model.sheet().unwrap().objects()[1].id();

    model.handle(Event::ObjectClicked(text));
    assert_eq!(model.selection(), Selection::TextSelected(text));

    model.handle(Event::ObjectClicked(image));
    assert_eq!(model.selection(), Selection::ImageSelected(image));
}

// すでに選択されているテキストをクリックしても、何も変わらない。
#[test]
fn clicking_the_selected_text_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);
    let before = model.sheet().unwrap().objects().to_vec();

    model.handle(Event::ObjectClicked(text));

    assert_eq!(model.selection(), Selection::TextSelected(text));
    assert_eq!(model.sheet().unwrap().objects(), before);
}

// 選択されているオブジェクトは、選択されているテキストである。
#[test]
fn selected_object_is_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());

    let text = add_text(&mut model);

    assert_eq!(model.selected_object().map(Object::id), Some(text));
    assert!(model.selected_object().unwrap().as_text().is_some());
}

// 選択されているテキストは、ドラッグで動く。
#[test]
fn selected_text_moves_when_dragged() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    add_text(&mut model);

    model
        .selected_mut()
        .expect("a text is selected")
        .handle(SelectedEvent::Dragged { x: 12.4, y: -7.6 });

    let text = &texts_of(&model)[0];
    assert_eq!((text.x(), text.y()), (12, -8));
}

// テキストの枠は、左と上の辺を含み、右と下の辺を含まない。
#[test]
fn text_contains_the_points_inside_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    add_text(&mut model);
    let text = &model.sheet().unwrap().objects()[0];

    assert!(text.contains((300., 350.)));
    assert!(text.contains((699.5, 449.5)));
    assert!(!text.contains((299.5, 400.)));
    assert!(!text.contains((700., 400.)));
    assert!(!text.contains((500., 349.5)));
    assert!(!text.contains((500., 450.)));
}

// 台紙が作られる前に、テキストを追加するボタンが押されたイベントが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn add_text_pressed_event_panics_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let mut model = Model::new(dir.path());

    model.handle(Event::AddTextPressed);
}
