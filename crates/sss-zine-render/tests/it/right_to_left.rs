use sss_zine_document::TextObject;
use sss_zine_render::{Caret, Geometry};

use super::support::{column_in, test_font_resources, text_in};

fn character_starts(text: &str) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut index = 0;
    for character in text.chars() {
        starts.push(index);
        index += character.len_utf16();
    }
    starts
}

fn assert_every_character_is_selectable_and_every_caret_is_reachable(object: &TextObject) {
    let text = object.text().to_owned();
    let length = text.encode_utf16().count();
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.geometry();
    let starts = character_starts(&text);
    for (index, start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(length);
        assert!(
            !geometry.selection_boxes((*start, end)).is_empty(),
            "{text:?}: the character at {start} has no box"
        );
        assert!(
            geometry.selection_boxes((*start, *start)).is_empty(),
            "{text:?}: the empty selection at {start} has a box"
        );
    }
    assert!(
        !geometry.selection_boxes((0, length)).is_empty(),
        "{text:?}"
    );
    for index in starts.iter().copied().chain([length]) {
        let caret = Caret::at(index);
        assert!(geometry.caret_bar(caret).is_some(), "{text:?}: {index}");
        assert_eq!(
            reached(geometry, caret),
            index,
            "{text:?}: the caret at {index} is not reached by a click on its bar"
        );
    }
}

fn reached(geometry: &Geometry, caret: Caret) -> usize {
    let (left, top, right, bottom) = geometry.caret_bar(caret).unwrap();
    geometry
        .index_at((f32::midpoint(left, right), f32::midpoint(top, bottom)))
        .index
}

// 縦書きのテキストに、右から左へ書くヘブライ語の「שלום」だけを入れても、落ちない。どの字も1字ずつ選べ、どの位置のキャレットも、そのバーを押すと置ける。
#[test]
fn column_of_hebrew_alone_does_not_panic() {
    assert_every_character_is_selectable_and_every_caret_is_reachable(&column_in(200, "שלום"));
}

// 縦書きで、日本語のあとにヘブライ語が続いても、落ちない。「あ」だけを選ぶと、「あ」の高さの箱が1つ出る。
#[test]
fn column_of_japanese_and_hebrew_selects_the_japanese_character_alone() {
    let object = column_in(200, "あשלום");
    assert_every_character_is_selectable_and_every_caret_is_reachable(&object);

    let resources = test_font_resources();
    let layout = resources.text_layout(&object, 1.);
    let boxes = layout.geometry().selection_boxes((0, 1));

    assert_eq!(boxes.len(), 1);
    assert!((boxes[0].1).abs() < 0.01, "{boxes:?}");
    assert!((boxes[0].3 - 20.).abs() < 0.01, "{boxes:?}");
}

// 縦書きで、右から左の並びの中に、数字と英字と空白が混ざっても、落ちない。
#[test]
fn column_of_hebrew_with_digits_and_latin_inside_does_not_panic() {
    assert_every_character_is_selectable_and_every_caret_is_reachable(&column_in(
        400,
        "שלום 123 abc עולם",
    ));
}

// 縦書きで、字がつながるアラビア語の「سلام」も、落ちない。
#[test]
fn column_of_joined_arabic_does_not_panic() {
    assert_every_character_is_selectable_and_every_caret_is_reachable(&column_in(200, "سلام"));
}

// 縦書きで、右から左の並びが列に入りきらず、次の列へ折り返しても、落ちない。列の字の位置の範囲を並べると、テキストの頭から末尾まで、切れ目なくつながる。
#[test]
fn hebrew_that_wraps_to_the_next_column_does_not_panic() {
    let object = column_in(50, "שלוםשלום");
    assert_every_character_is_selectable_and_every_caret_is_reachable(&object);

    let resources = test_font_resources();
    let layout = resources.text_layout(&object, 1.);
    let geometry = layout.geometry();
    let columns: Vec<(usize, usize)> = (0..geometry.line_count())
        .map(|line| geometry.line_ends(line))
        .collect();

    let mut ends = columns.clone();
    ends.sort_unstable();

    assert!(columns.len() > 1, "{columns:?}");
    assert_eq!(ends[0].0, 0, "{columns:?}");
    assert_eq!(ends.last().unwrap().1, 8, "{columns:?}");
    for pair in ends.windows(2) {
        assert_eq!(pair[0].1, pair[1].0, "{columns:?}");
    }
}

// 横書きでは、右から左へ書く字を入れても、もともと落ちない。どの字も1字ずつ選べ、どの位置のキャレットも、そのバーを押すと置ける。
#[test]
fn row_of_right_to_left_text_does_not_panic_and_selects_each_character() {
    for text in ["שלום", "あשלום", "שלום 123 abc עולם", "سلام"] {
        assert_every_character_is_selectable_and_every_caret_is_reachable(&text_in(400, text));
    }
}
