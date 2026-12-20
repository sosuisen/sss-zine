use sss_zine_document::{Frame, TextObject, WritingMode};

use super::support::{test_font_resources, text_object};

fn text_in(width: i64, text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, width, 100),
        20,
        WritingMode::HorizontalTb,
        text,
    )
}

// テスト用のフォントだけを持つリソースでは、20pxの字の1行の高さは、どの機械でも30pxである。2行では60pxである。
#[test]
fn line_of_the_test_font_is_30px_high_at_20px() {
    let resources = test_font_resources();

    let one = resources.text_layout(&text_in(100, "あ"), 1.).height();
    let two = resources.text_layout(&text_in(100, "あ\nA"), 1.).height();

    assert_eq!((one, two), (30., 60.));
}
