use sss_zine_core::{Event, Selection, WritingMode};

use super::images::model_with_sheet;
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
