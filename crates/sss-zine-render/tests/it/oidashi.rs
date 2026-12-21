use sss_zine_document::{Frame, TextAlign, TextObject, WritingMode};
use sss_zine_render::Caret;

use super::support::{test_font_resources, text_object};

type Ends = (usize, usize);
type Span = (f32, f32);

fn text_in(width: i64, text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, width, 100),
        20,
        WritingMode::HorizontalTb,
        text,
    )
}

fn column_in(height: i64, text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, 200, height),
        20,
        WritingMode::VerticalRl,
        text,
    )
}

fn lines_and_spans(object: &TextObject) -> (Vec<Ends>, Vec<Span>) {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.geometry();
    let lines = (0..geometry.line_count())
        .map(|line| geometry.line_ends(line))
        .collect();
    let end = object.text().encode_utf16().count();
    let spans = geometry
        .cell_boxes((0, end))
        .iter()
        .map(|edges| {
            if geometry.is_vertical() {
                (edges.1, edges.3)
            } else {
                (edges.0, edges.2)
            }
        })
        .collect();
    (lines, spans)
}

fn assert_spans(actual: &[Span], expected: &[Span]) {
    let is_near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let is_same = actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| is_near(a.0, b.0) && is_near(a.1, b.1));
    assert!(is_same, "{actual:?}, expected {expected:?}");
}

// 追い出しで短くなった行は、字の間を同じだけ広げて、行の最後の字が枠の右の端で終わる。幅85pxの枠の「ああああっあ」では、1行目の3字の間が12.5pxずつ空く。段落の最後の行は、広がらない。
#[test]
fn line_shortened_by_pushing_out_is_widened_to_the_frame_edge() {
    let (lines, spans) = lines_and_spans(&text_in(85, "ああああっあ"));

    assert_eq!(lines, [(0, 3), (3, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (32.5, 52.5),
            (65., 85.),
            (0., 20.),
            (20., 40.),
            (40., 60.),
        ],
    );
}

// 広げるときも、行の頭に置かない字はその前の字から離れず、行の末尾に置かない字はその次の字から離れない。幅105pxの枠の「あ「かーあっあ」では、1行目の空きの25pxは、すべて「あ」と「「」の間に入る。
#[test]
fn widening_keeps_the_marks_next_to_their_characters() {
    let (lines, spans) = lines_and_spans(&text_in(105, "あ「かーあっあ"));

    assert_eq!(lines, [(0, 4), (4, 7)]);
    assert_spans(
        &spans[..4],
        &[(0., 20.), (45., 65.), (65., 85.), (85., 105.)],
    );
}

// 英語の単語のある行は、先に単語の間の空白を、1つにつきフォントサイズの半分まで広げる。残りは、字の間に分ける。単語の中は、広げない。幅125pxの枠の「aa bb あああっあ」では、2つの空白が10pxずつ広がり、残りの8.36pxが「あ」と「あ」の間に入る。
#[test]
fn widening_uses_the_word_spaces_first() {
    let (lines, spans) = lines_and_spans(&text_in(125, "aa bb あああっあ"));

    assert_eq!(lines, [(0, 8), (8, 11)]);
    assert_spans(
        &spans[..8],
        &[
            (0., 10.96),
            (10.96, 21.92),
            (31.92, 37.72),
            (37.72, 49.28),
            (49.28, 60.84),
            (70.84, 76.64),
            (76.64, 96.64),
            (105., 125.),
        ],
    );
}

// 広げられる所のない行は、短いままである。幅100pxの枠の「bb aaaaaaっあ」では、1行目の「bb」は動かない。
#[test]
fn line_of_one_word_stays_short() {
    let (lines, spans) = lines_and_spans(&text_in(100, "bb aaaaaaっあ"));

    assert_eq!(lines, [(0, 3), (3, 10), (10, 11)]);
    assert_spans(&spans[..2], &[(0., 11.56), (11.56, 23.12)]);
}

// 禁則に当たらない所で折り返した行は、広げない。幅70pxの枠の「あああああ」の1行目は、60pxで終わる。
#[test]
fn line_that_wraps_without_kinsoku_is_not_widened() {
    let (lines, spans) = lines_and_spans(&text_in(70, "あああああ"));

    assert_eq!(lines, [(0, 3), (3, 5)]);
    assert_spans(&spans[..3], &[(0., 20.), (20., 40.), (40., 60.)]);
}

// 英語の単語が、あとに付く記号と一緒に次の行へ送られるのは、禁則の追い出しではなく、単語の折り返しである。その行は、広げない。幅91pxの枠の「aa aa bbb-cc」では、1行目の2つ目の単語は動かない。
#[test]
fn line_that_wraps_before_an_english_word_with_a_mark_is_not_widened() {
    let (lines, spans) = lines_and_spans(&text_in(91, "aa aa bbb-cc"));

    assert_eq!(lines[0], (0, 6));
    assert_spans(&spans[3..5], &[(27.72, 38.68), (38.68, 49.64)]);
}

// 追い出しで広げた行は、右揃えでも中央揃えでも両端揃えでも、左揃えと同じ位置に並ぶ。
#[test]
fn widened_line_fills_the_width_in_every_alignment() {
    let (_, left) = lines_and_spans(&text_in(85, "ああああっあ"));

    for align in [TextAlign::Right, TextAlign::Center, TextAlign::Justify] {
        let mut text = text_in(85, "ああああっあ");
        let mut format = text.format();
        format.align = align;
        text.set_format(format);

        let (_, spans) = lines_and_spans(&text);

        assert_spans(&spans[..3], &left[..3]);
    }
}

// キャレットと選択の四角は、広げた字の位置に合う。2字目の前のキャレットは32.5pxに立ち、1行目の選択の四角は、枠の右の端の85pxまで続く。
#[test]
fn caret_and_selection_follow_the_widened_characters() {
    let resources = test_font_resources();
    let layout = resources.text_layout(&text_in(85, "ああああっあ"), 1.);
    let geometry = layout.geometry();

    let bar = geometry.caret_bar(Caret::at(1)).unwrap();
    let boxes = geometry.selection_boxes((0, 3));

    assert!((bar.0 - 32.5).abs() < 0.01, "{bar:?}");
    assert_eq!(boxes.len(), 1);
    assert!(boxes[0].0.abs() < 0.01, "{boxes:?}");
    assert!((boxes[0].2 - 85.).abs() < 0.01, "{boxes:?}");
}

// 縦書きでも、追い出しで短くなった列は、字の間を同じだけ広げて、列の最後の字が枠の下の端で終わる。行の頭に置かない字と、行の末尾に置かない字は、離れない。
#[test]
fn column_shortened_by_pushing_out_is_widened_to_the_frame_edge() {
    let (columns, spans) = lines_and_spans(&column_in(85, "ああああっあ"));
    let (_, marks) = lines_and_spans(&column_in(105, "あ「かーあっあ"));

    assert_eq!(columns, [(0, 3), (3, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (32.5, 52.5),
            (65., 85.),
            (0., 20.),
            (20., 40.),
            (40., 60.),
        ],
    );
    assert_spans(
        &marks[..4],
        &[(0., 20.), (45., 65.), (65., 85.), (85., 105.)],
    );
}

// 縦書きでも、単語の間の空白は、フォントサイズの半分まで広がり、英字の単語の中は広がらない。高さ100pxの枠の「bb aaaaaaっあ」では、空白の前が10px空き、1列目は93.72pxで終わる。
#[test]
fn column_widens_its_word_space_but_not_the_inside_of_a_word() {
    let (columns, spans) = lines_and_spans(&column_in(100, "bb aaaaaaっあ"));

    assert_eq!(columns, [(0, 8), (8, 11)]);
    assert_spans(
        &spans[..4],
        &[(0., 11.56), (11.56, 23.12), (33.12, 38.92), (38.92, 49.88)],
    );
    assert!((spans[7].1 - 93.72).abs() < 0.01, "{spans:?}");
}

// 縦書きのキャレットも、広げた字の位置に合う。2字目の前のキャレットは、上から32.5pxの所に描かれる。
#[test]
fn caret_of_a_column_follows_the_widened_characters() {
    let resources = test_font_resources();
    let layout = resources.text_layout(&column_in(85, "ああああっあ"), 1.);

    let bar = layout.geometry().caret_bar(Caret::at(1)).unwrap();

    assert!((bar.1 - 32.5).abs() < 0.01, "{bar:?}");
}
