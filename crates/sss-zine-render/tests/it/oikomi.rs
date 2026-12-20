use sss_zine_document::{Frame, Object, TextObject, WritingMode};

use super::support::{Picture, WHITE, is_near, test_font_resources, text_object};

type CellBox = (f32, f32, f32, f32);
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

fn lines_and_boxes(object: &TextObject) -> (Vec<Ends>, Vec<Span>) {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.horizontal().unwrap();
    let lines = (0..geometry.line_count())
        .map(|line| geometry.line_ends(line))
        .collect();
    let end = object.text().encode_utf16().count();
    let boxes: Vec<CellBox> = geometry.cell_boxes((0, end));
    (
        lines,
        boxes.iter().map(|edges| (edges.0, edges.2)).collect(),
    )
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

// 行の頭に来るはずの「。」は、その後ろ半分の空きを落とせば行に入るときは、行の末尾に残る（追い込み）。幅90pxの枠（折り返しの幅は91px）では、「。」の枠は80pxから91pxまでになり、ほかの字は動かない。
#[test]
fn full_stop_stays_at_the_end_of_the_line_when_dropping_its_blank_makes_it_fit() {
    let (lines, spans) = lines_and_boxes(&text_in(90, "あ、ああ。あ"));

    assert_eq!(lines, [(0, 5), (5, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 40.),
            (40., 60.),
            (60., 80.),
            (80., 91.),
            (0., 20.),
        ],
    );
}

// 行の末尾の「。」の空きを落としても足りないときは、行の中の「、」の後ろの空きも詰める。幅85pxの枠（折り返しの幅は86px）では、「。」が10px、「、」が4px詰まり、「。」は行に残る。
#[test]
fn comma_inside_the_line_is_squeezed_when_the_blank_of_the_last_mark_is_not_enough() {
    let (lines, spans) = lines_and_boxes(&text_in(85, "あ、ああ。あ"));

    assert_eq!(lines, [(0, 5), (5, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 36.),
            (36., 56.),
            (56., 76.),
            (76., 86.),
            (0., 20.),
        ],
    );
}

// 行の末尾に残るはずの開きかっこは、行の中の約物の空きを詰めれば次の字が入るときは、次の字と一緒に行に残る。幅85pxの枠では、「、」の後ろと「「」の前が7pxずつ詰まる。
#[test]
fn opening_bracket_keeps_its_next_character_on_the_line_by_squeezing() {
    let (lines, spans) = lines_and_boxes(&text_in(85, "ああ、「あああ"));

    assert_eq!(lines, [(0, 5), (5, 7)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 40.),
            (40., 53.),
            (53., 66.),
            (66., 86.),
            (0., 20.),
            (20., 40.),
        ],
    );
}

// 前の空きを詰めた開きかっこは、詰めた分だけ左に描かれ、次の字に重ならない。幅45pxの枠の「、「あ」では、かっこの枠は13pxから26pxまでで、25pxと26pxの縦の線の上にインクがない。
#[test]
fn squeezed_opening_bracket_is_drawn_inside_its_box() {
    let text = text_in(45, "、「あ");
    let (lines, spans) = lines_and_boxes(&text);
    let mut picture = Picture::new(60, 40);

    picture.draw_object(&Object::Text(text), 1., &test_font_resources());

    assert_eq!(lines, [(0, 3)]);
    assert_spans(&spans, &[(0., 13.), (13., 26.), (26., 46.)]);
    for x in [25, 26] {
        for y in 0..30 {
            let color = picture.color_at(x, y);
            assert!(is_near(color, WHITE), "({x}, {y}): {color:?}");
        }
    }
}
