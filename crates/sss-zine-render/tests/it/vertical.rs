use sss_zine_document::{Frame, WritingMode};

use super::support::{test_font_resources, text_object};

fn columns_of(height: i64, text: &str) -> Vec<(usize, usize)> {
    let object = text_object(
        1,
        Frame::whole(0, 0, 200, height),
        20,
        WritingMode::VerticalRl,
        text,
    );
    let resources = test_font_resources();
    let layout = resources.text_layout(&object, 1.);
    let geometry = layout.geometry();
    (0..geometry.line_count())
        .map(|column| geometry.line_ends(column))
        .collect()
}

// 縦書きでも、句読点は列の頭に来ない。空きを詰めても列に入らない「。」は、前の字と一緒に次の列へ送られる。
#[test]
fn full_stop_does_not_start_a_column_and_takes_the_character_before_it_along() {
    let columns = columns_of(45, "ああ。あ");

    assert_eq!(columns, [(0, 1), (1, 3), (3, 4)]);
}

// 縦書きでも、開きかっこは列の末尾に残らず、閉じかっこと句点の並びと小さい「っ」は列の頭に来ない。空きを詰めても列に入らないときは、次の列へ送られる。
#[test]
fn brackets_and_small_kana_follow_the_same_rule_in_a_column() {
    assert_eq!(columns_of(45, "あ「ああ"), [(0, 1), (1, 3), (3, 4)]);
    assert_eq!(columns_of(55, "ああ」。あ"), [(0, 1), (1, 4), (4, 5)]);
    assert_eq!(columns_of(50, "ああっあ"), [(0, 1), (1, 3), (3, 4)]);
}

// 禁則に当たる字がなければ、縦書きの字は、列に入るだけ並んでから次の列へ送られる。英字の単語の途中でも折り返す。
#[test]
fn column_without_marks_wraps_after_as_many_characters_as_fit() {
    assert_eq!(columns_of(50, "あああああ"), [(0, 2), (2, 4), (4, 5)]);
    assert_eq!(columns_of(50, "aaaaaaaa"), [(0, 4), (4, 8)]);
}
