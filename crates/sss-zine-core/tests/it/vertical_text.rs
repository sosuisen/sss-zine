use sss_zine_core::{Event, Model, Selection};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, WritingMode, read_zine};

use super::images::model_with_sheet;
use super::saving::{manifest, saved};
use super::text::texts_of;

// 縦書きテキストを追加するボタンが押されると、文字のない縦書きのテキストオブジェクトが足され、選択される。
#[test]
fn pressing_the_add_vertical_text_button_adds_a_selected_vertical_text() {
    let mut model = model_with_sheet();

    model.handle(Event::AddVerticalTextPressed);

    let texts = texts_of(&model);
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].text(), "");
    assert_eq!(texts[0].writing_mode(), WritingMode::VerticalRl);
    assert_eq!(model.selection(), Selection::TextSelected(texts[0].id()));
}

// 足された縦書きのテキストは、幅100px、高さ400pxの枠を持ち、枠の中心が台紙の中心に来る。
#[test]
fn added_vertical_text_has_a_frame_of_100_by_400_at_the_center_of_the_sheet() {
    let mut model = model_with_sheet();

    model.handle(Event::AddVerticalTextPressed);

    let text = &texts_of(&model)[0];
    assert_eq!((text.width(), text.height()), (100., 400.));
    assert_eq!((text.x(), text.y()), (450., 200.));
}

// 「テキストを追加」で足されたテキストは、横書きである。
#[test]
fn text_added_by_the_add_text_button_is_horizontal() {
    let mut model = model_with_sheet();

    model.handle(Event::AddTextPressed);

    assert_eq!(
        texts_of(&model)[0].writing_mode(),
        WritingMode::HorizontalTb
    );
}

// 台紙が作られる前に、縦書きテキストを追加するボタンが押されたイベントが届くと、panicする。
#[test]
#[should_panic]
fn add_vertical_text_pressed_event_panics_before_the_sheet_is_made() {
    let mut model = Model::new(None);

    model.handle(Event::AddVerticalTextPressed);
}

// 保存したファイルのテキストオブジェクトには、`writing_mode`がいつも書かれる。横書きは`horizontal-tb`、縦書きは`vertical-rl`である。
#[test]
fn saved_texts_always_have_their_writing_mode() {
    let mut model = model_with_sheet();
    model.handle(Event::AddTextPressed);
    model.handle(Event::AddVerticalTextPressed);

    let manifest = manifest(&saved(&mut model));

    assert_eq!(manifest["objects"][0]["writing_mode"], "horizontal-tb");
    assert_eq!(manifest["objects"][1]["writing_mode"], "vertical-rl");
}

// 縦書きのテキストオブジェクトは、保存して読み直しても縦書きである。
#[test]
fn vertical_text_stays_vertical_when_saved_and_read() {
    let mut model = model_with_sheet();
    model.handle(Event::AddVerticalTextPressed);

    let sheet = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let text = sheet.objects()[0].as_text().unwrap();
    assert_eq!(text.writing_mode(), WritingMode::VerticalRl);
}

// 縦書きのテキストを複製すると、複製も縦書きである。
#[test]
fn duplicate_of_a_vertical_text_is_vertical() {
    let mut model = model_with_sheet();
    model.handle(Event::AddVerticalTextPressed);

    model.handle(Event::DuplicatePressed { random: 5 });

    let texts = texts_of(&model);
    assert_eq!(texts.len(), 2);
    assert_eq!(texts[1].writing_mode(), WritingMode::VerticalRl);
}
