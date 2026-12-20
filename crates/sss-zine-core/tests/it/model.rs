use sss_zine_core::{Effect, Event, FileEffect, Model};
use sss_zine_document::SheetSize;

fn size(width: u32, height: u32) -> SheetSize {
    SheetSize::parse(&width.to_string(), &height.to_string()).unwrap()
}

// アプリは、台紙がない状態で始まる。
#[test]
fn model_starts_without_a_sheet() {
    let model = Model::new(None);

    assert!(model.sheet().is_none());
}

// 台紙のサイズが選ばれたイベントで、指定のサイズの台紙が作られる。
#[test]
fn sheet_size_chosen_event_makes_a_sheet_of_the_given_size() {
    let mut model = Model::new(None);

    model.handle(Event::SheetSizeChosen(size(800, 600)));

    assert_eq!(model.sheet().unwrap().size(), size(800, 600));
}

// 台紙があるときに、台紙のサイズが選ばれたイベントが届くと、panicする。台紙を作れるのは、起動のときの1回だけである。
#[test]
#[should_panic]
fn sheet_size_chosen_event_panics_when_a_sheet_exists() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(size(800, 600)));

    model.handle(Event::SheetSizeChosen(size(800, 600)));
}

// 初めての起動では、前回のサイズは、最初の規定値であるA4(144dpi)の1192px×1684pxである。
#[test]
fn last_sheet_size_is_the_default_on_the_first_launch() {
    let model = Model::new(None);

    assert_eq!(model.last_sheet_size(), size(1192, 1684));
}

// 台紙を作ると、モデルは、設定のファイルに書く中身を、エフェクトで返す。その中身から始めたモデルは、同じサイズを前回のサイズとして答える。
#[test]
fn created_sheet_size_is_returned_as_settings_and_read_on_the_next_launch() {
    let mut first = Model::new(None);

    let effects = first.handle(Event::SheetSizeChosen(size(640, 480)));

    let [Effect::File(FileEffect::WriteSettings(content))] = &effects[..] else {
        panic!("{effects:?}");
    };
    let second = Model::new(Some(content));
    assert_eq!(second.last_sheet_size(), size(640, 480));
}

// 設定の中身が壊れているとき、または台紙サイズとして正しくない値を持つときは、既定の値になる。
#[test]
fn broken_settings_give_the_default_size() {
    for content in [
        "not json",
        "{}",
        r#"{"sheet_width": 0, "sheet_height": 100}"#,
        r#"{"sheet_width": 100, "sheet_height": 99999}"#,
        r#"{"sheet_width": "wide", "sheet_height": 100}"#,
    ] {
        let model = Model::new(Some(content));

        assert_eq!(model.last_sheet_size(), size(1192, 1684), "{content}");
    }
}

// テキストの追加、オブジェクトのクリック、表示領域の大きさの変更では、エフェクトは返らない。
#[test]
fn events_that_only_change_the_model_return_no_effect() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(size(640, 480)));

    let added = model.handle(Event::AddTextPressed);
    let first = model.sheet().unwrap().objects()[0].id();
    model.handle(Event::AddTextPressed);
    let clicked = model.handle(Event::ObjectClicked(first));
    let resized = model.handle(Event::ViewResized {
        width: 800.,
        height: 600.,
    });

    assert_eq!((added, clicked, resized), (vec![], vec![], vec![]));
}
