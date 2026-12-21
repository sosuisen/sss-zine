use sss_zine_document::{Frame, LetterSpacing, TextAlign, TextObject, WritingMode};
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

fn formatted(mut text: TextObject, align: TextAlign, spacing: i32) -> TextObject {
    let mut format = text.format();
    format.align = align;
    format.letter_spacing = LetterSpacing::new(spacing).unwrap();
    text.set_format(format);
    text
}

fn lines_and_spans(object: &TextObject) -> (Vec<Ends>, Vec<Span>) {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.geometry();
    let end = object.text().encode_utf16().count();
    (
        (0..geometry.line_count())
            .map(|line| geometry.line_ends(line))
            .collect(),
        geometry
            .cell_boxes((0, end))
            .iter()
            .map(|edges| (edges.0, edges.2))
            .collect(),
    )
}

fn assert_spans(actual: &[Span], expected: &[Span]) {
    let is_same = actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
    assert!(is_same, "{actual:?}, expected {expected:?}");
}

// 狭い枠で、かなと英字の単語が混ざると、単語は途中で切らずに、次の行へ送る。単語が枠より広いときだけ、単語の途中で折り返す。
#[test]
fn latin_word_between_kana_moves_to_the_next_line_as_a_whole() {
    let (lines, _) = lines_and_spans(&text_in(50, "あAbcい"));
    let (narrow, _) = lines_and_spans(&text_in(30, "Abc"));

    assert_eq!(lines, [(0, 1), (1, 4), (4, 5)]);
    assert_eq!(narrow, [(0, 2), (2, 3)]);
}

// 文字の間隔が負のときも、間隔は字の左と右に半分ずつ足される。-10%なら、字の箱は1pxずつ左右にはみ出して重なる。
#[test]
fn negative_letter_spacing_overlaps_the_cells_by_half_on_each_side() {
    let text = formatted(text_in(100, "あいう"), TextAlign::Left, -10);

    let (lines, spans) = lines_and_spans(&text);

    assert_eq!(lines, [(0, 3)]);
    assert_spans(&spans, &[(-1., 19.), (17., 37.), (35., 55.)]);
}

// 行の頭に置けない字が、1行に入りきらないほど続くときは、入るだけ並べて折り返す。どの字も、どれかの行に入る。
#[test]
fn run_of_marks_longer_than_a_line_wraps_inside_the_run() {
    let (lines, _) = lines_and_spans(&text_in(60, "あ。。。。。。。"));

    assert_eq!(lines.first().map(|line| line.0), Some(0));
    assert_eq!(lines.last().map(|line| line.1), Some(8));
    assert!(
        lines.windows(2).all(|pair| pair[0].1 == pair[1].0),
        "{lines:?}"
    );
    assert!(lines.iter().all(|line| line.0 < line.1), "{lines:?}");
    assert!(lines.len() >= 2, "{lines:?}");
}

// 行の末尾の空白は、枠より長く続いても、次の行へ送らない。枠の外へ出る空白の箱は、折り返しの幅からフォントサイズ1つ分だけ右の所で止まる。キャレットも、そこより右へは行かない。
#[test]
fn trailing_spaces_longer_than_the_line_stay_on_it_and_stop_at_the_edge() {
    let text = text_in(60, &format!("あ{}い", " ".repeat(20)));
    let resources = test_font_resources();
    let layout = resources.text_layout(&text, 1.);
    let geometry = layout.geometry();

    let (lines, spans) = lines_and_spans(&text);
    let end_of_first = Caret {
        index: 21,
        is_upstream: true,
    };

    assert_eq!(lines, [(0, 21), (21, 22)]);
    assert!((geometry.caret_offset(end_of_first) - 81.).abs() < 0.01);
    assert!(spans.iter().all(|span| span.1 <= 81.01), "{spans:?}");
}

// 追い込みで詰めた行は、ちょうど折り返しの幅になる。右揃えでも両端揃えでも、その行の字は、左揃えのときと同じ位置に並ぶ。
#[test]
fn squeezed_line_fills_the_width_in_every_alignment() {
    let (_, left) = lines_and_spans(&text_in(85, "あ、ああ。あ"));

    for align in [TextAlign::Right, TextAlign::Justify, TextAlign::Center] {
        let (lines, spans) = lines_and_spans(&formatted(text_in(85, "あ、ああ。あ"), align, 0));

        assert_eq!(lines, [(0, 5), (5, 6)], "{align:?}");
        assert_spans(&spans[..5], &left[..5]);
    }
}
