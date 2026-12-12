use sss_zine_core::{
    Event, Model, Object, ObjectId, SelectedEvent, Selection, SheetSize, TextObject,
};
use tempfile::TempDir;

use super::images::{drop_at, model_with_sheet, png};

fn texts_of(model: &Model) -> Vec<TextObject> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .filter_map(Object::as_text)
        .cloned()
        .collect()
}

fn resize_view(model: &mut Model, width: f32, height: f32) {
    model.handle(Event::ViewResized { width, height });
}

fn add_text(model: &mut Model) -> ObjectId {
    model.handle(Event::AddTextPressed);
    model.sheet().unwrap().objects().last().unwrap().id()
}

// テキストを追加するボタンが押されると、「テキスト」と書かれたテキストのオブジェクトが、台紙に足される。
#[test]
fn pressing_the_add_text_button_adds_a_text_object_to_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());

    model.handle(Event::AddTextPressed);

    let objects = model.sheet().unwrap().objects();
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].as_text().unwrap().text(), "テキスト");
    assert!(objects[0].as_image().is_none());
}

// 足されたテキストは、幅が400pxで、横は台紙の中央に置かれる。上端は、台紙の中心からフォントサイズの半分だけ上に来る。
#[test]
fn added_text_is_400_wide_at_the_center_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());

    model.handle(Event::AddTextPressed);

    let text = &texts_of(&model)[0];
    assert_eq!(text.width(), 400);
    assert_eq!((text.x(), text.y()), (300, 384));
}

// テキストの高さは、画面が文字を組んだ高さを伝えるまで、0pxである。
#[test]
fn height_of_a_text_is_zero_until_the_screen_tells_it() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());

    model.handle(Event::AddTextPressed);

    assert_eq!(texts_of(&model)[0].height(), 0);
}

// 画面が、文字を組んだ高さを伝えると、テキストの高さになる。高さは、整数のピクセルに丸める。
#[test]
fn height_of_a_text_is_the_height_that_the_screen_measured() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    resize_view(&mut model, 1032., 832.);
    let text = add_text(&mut model);

    model.handle(Event::TextMeasured {
        id: text,
        height: 40.4,
    });

    assert_eq!(texts_of(&model)[0].height(), 40);
}

// 縮めて表示された台紙では、画面が伝えた高さを表示倍率で割った値が、テキストの高さになる。
#[test]
fn measured_height_is_divided_by_the_scale_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    resize_view(&mut model, 532., 832.);
    assert_eq!(model.scale(), Some(0.5));
    let text = add_text(&mut model);

    model.handle(Event::TextMeasured {
        id: text,
        height: 21.,
    });

    assert_eq!(texts_of(&model)[0].height(), 42);
}

// 画面の長さは、表示倍率で割って、台紙の長さに直される。表示倍率が決まっていないときと、0のときは、直せない。
#[test]
fn length_on_the_screen_is_turned_into_a_length_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    assert_eq!(model.sheet_length(21.), None);

    resize_view(&mut model, 532., 832.);
    assert_eq!(model.sheet_length(21.), Some(42));
    assert_eq!(model.sheet_length(20.7), Some(41));

    resize_view(&mut model, 32., 832.);
    assert_eq!(model.sheet_length(21.), None);
}

// 表示倍率が決まっていないときに、文字を組んだ高さが届いても、テキストの高さは変わらない。
#[test]
fn measured_height_changes_nothing_while_the_scale_is_unknown() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let text = add_text(&mut model);
    let before = model.sheet().unwrap().objects().to_vec();

    model.handle(Event::TextMeasured {
        id: text,
        height: 40.,
    });

    assert_eq!(model.sheet().unwrap().objects(), before);
    assert_eq!(model.selection(), Selection::TextSelected(text));
}

// 表示倍率が0のときに、文字を組んだ高さが届いても、何も変わらない。
#[test]
fn measured_height_changes_nothing_while_the_scale_is_zero() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    resize_view(&mut model, 32., 832.);
    assert_eq!(model.scale(), Some(0.));
    let text = add_text(&mut model);
    let before = model.sheet().unwrap().objects().to_vec();

    model.handle(Event::TextMeasured {
        id: text,
        height: 40.,
    });

    assert_eq!(model.sheet().unwrap().objects(), before);
    assert_eq!(model.selection(), Selection::TextSelected(text));
}

// 台紙の上にないオブジェクトのIDで、文字を組んだ高さが届くと、panicする。
#[test]
#[should_panic(expected = "contract: TextMeasured must name a text")]
fn text_measured_event_panics_for_an_object_that_is_not_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut other = model_with_sheet(dir.path());
    add_text(&mut other);
    let missing = add_text(&mut other);
    let mut model = model_with_sheet(dir.path());
    resize_view(&mut model, 1032., 832.);
    add_text(&mut model);

    model.handle(Event::TextMeasured {
        id: missing,
        height: 40.,
    });
}

// 文字を組んだ高さが伝わっても、選択も、ほかのオブジェクトも変わらない。
#[test]
fn measured_height_changes_only_the_height_of_that_text() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    resize_view(&mut model, 1032., 832.);
    let first = add_text(&mut model);
    let second = add_text(&mut model);

    model.handle(Event::TextMeasured {
        id: second,
        height: 40.,
    });
    model.handle(Event::ObjectClicked(first));
    model.handle(Event::TextMeasured {
        id: second,
        height: 50.,
    });

    let texts = texts_of(&model);
    assert_eq!((texts[0].height(), texts[1].height()), (0, 50));
    assert_eq!(model.selection(), Selection::TextSelected(first));
}

// 画像のIDで、文字を組んだ高さが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn text_measured_event_panics_for_an_image() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    resize_view(&mut model, 1032., 832.);
    let file = png(dir.path(), "sample.png", 20, 10);
    drop_at(&mut model, &file, 500., 400.);
    let image = model.sheet().unwrap().objects()[0].id();

    model.handle(Event::TextMeasured {
        id: image,
        height: 40.,
    });
}

// 台紙が作られる前に、文字を組んだ高さが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn text_measured_event_panics_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let mut other = model_with_sheet(dir.path());
    let text = add_text(&mut other);
    let mut model = Model::new(dir.path());

    model.handle(Event::TextMeasured {
        id: text,
        height: 40.,
    });
}

// 台紙がテキストの幅より狭いとき、足されたテキストは、台紙からはみ出して中央に置かれる。
#[test]
fn added_text_is_centered_on_a_sheet_narrower_than_the_text() {
    let dir = TempDir::new().unwrap();
    let mut model = Model::new(dir.path());
    model.handle(Event::SheetSizeChosen(SheetSize::new(200, 50).unwrap()));

    model.handle(Event::AddTextPressed);

    let text = &texts_of(&model)[0];
    assert_eq!((text.x(), text.y()), (-100, 9));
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

// テキストの四角は、左と上の辺を含み、右と下の辺を含まない。高さは、画面が伝えた高さである。
#[test]
fn text_contains_the_points_inside_its_rectangle() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    resize_view(&mut model, 1032., 832.);
    let id = add_text(&mut model);
    model.handle(Event::TextMeasured { id, height: 40. });
    let text = &model.sheet().unwrap().objects()[0];

    assert!(text.contains((300., 384.)));
    assert!(text.contains((699.5, 423.5)));
    assert!(!text.contains((299.5, 400.)));
    assert!(!text.contains((700., 400.)));
    assert!(!text.contains((500., 383.5)));
    assert!(!text.contains((500., 424.)));
}

// 台紙が作られる前に、テキストを追加するボタンが押されたイベントが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn add_text_pressed_event_panics_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let mut model = Model::new(dir.path());

    model.handle(Event::AddTextPressed);
}
