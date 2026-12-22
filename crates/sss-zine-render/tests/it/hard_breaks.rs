use sss_zine_document::{Frame, TextObject, WritingMode};
use sss_zine_render::Caret;

use super::support::{test_font_resources, text_object};

type Edges = (f32, f32, f32, f32);
type Ends = (usize, usize);

fn text_of(mode: WritingMode, text: &str) -> TextObject {
    text_object(1, Frame::whole(0, 0, 200, 100), 20, mode, text)
}

fn lines_and_boxes(object: &TextObject) -> (Vec<Ends>, Vec<Edges>) {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.geometry();
    let end = object.text().encode_utf16().count();
    (
        (0..geometry.line_count())
            .map(|line| geometry.line_ends(line))
            .collect(),
        geometry.cell_boxes((0, end)),
    )
}

// 行区切り（U+2028）、段落区切り（U+2029）、垂直タブ、改ページ、復帰（CR）、次行（NEL、U+0085）は、改行（LF）と同じに、行を分ける。次の行の字は、行の頭から並び、前の行の字に重ならない。区切りの字は、箱を持たない。
#[test]
fn every_line_break_character_starts_a_new_line() {
    let (expected_lines, expected_boxes) =
        lines_and_boxes(&text_of(WritingMode::HorizontalTb, "あ\nい"));
    assert_eq!(expected_lines, [(0, 1), (2, 3)]);

    for separator in ['\u{2028}', '\u{2029}', '\u{b}', '\u{c}', '\r', '\u{85}'] {
        let text = format!("あ{separator}い");
        let (lines, boxes) = lines_and_boxes(&text_of(WritingMode::HorizontalTb, &text));

        assert_eq!(lines, expected_lines, "{separator:?}");
        assert_eq!(boxes, expected_boxes, "{separator:?}");
    }
}

// 縦書きでも、どの区切りの字も、改行と同じに列を分ける。列の間隔は、改行のときと同じである。
#[test]
fn every_line_break_character_starts_a_new_column() {
    let (expected_lines, expected_boxes) =
        lines_and_boxes(&text_of(WritingMode::VerticalRl, "あ\nい"));
    assert_eq!(expected_lines, [(0, 1), (2, 3)]);

    for separator in ['\u{2028}', '\u{2029}', '\u{b}', '\u{c}', '\r', '\u{85}'] {
        let text = format!("あ{separator}い");
        let (lines, boxes) = lines_and_boxes(&text_of(WritingMode::VerticalRl, &text));

        assert_eq!(lines, expected_lines, "{separator:?}");
        assert_eq!(boxes, expected_boxes, "{separator:?}");
    }
}

// CRとLFの並びは、1つの改行である。間に空の行はできず、CRは箱もすき間も持たない。次の行は、LFのあとの位置（UTF-16で3）から始まる。CRとLFの間の位置のキャレットは、前の行の末尾に描く。横書きでも縦書きでも同じである。
#[test]
fn carriage_return_and_line_feed_are_one_line_break() {
    for mode in [WritingMode::HorizontalTb, WritingMode::VerticalRl] {
        let (expected_lines, expected_boxes) = lines_and_boxes(&text_of(mode, "あ\nい"));
        let object = text_of(mode, "あ\r\nい");
        let (lines, boxes) = lines_and_boxes(&object);
        let resources = test_font_resources();
        let layout = resources.text_layout(&object, 1.);
        let geometry = layout.geometry();

        assert_eq!(expected_lines, [(0, 1), (2, 3)]);
        assert_eq!(lines, [(0, 1), (3, 4)], "{mode:?}");
        assert_eq!(boxes, expected_boxes, "{mode:?}");
        assert_eq!(
            geometry.caret_bar(Caret::at(2)),
            geometry.caret_bar(Caret::at(1)),
            "{mode:?}"
        );
    }
}
