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

// 詰められる約物が行にないときは、行の頭に来るはずの小さい「っ」は、前の字と一緒に次の行へ送られる（追い出し）。行に「、」があり、その空きで足りるときは、「っ」は行に残る。
#[test]
fn small_kana_is_pushed_to_the_next_line_unless_a_mark_of_the_line_can_be_squeezed() {
    let (pushed, _) = lines_and_boxes(&text_in(85, "ああああっあ"));
    let (kept, spans) = lines_and_boxes(&text_in(90, "あ、ああっあ"));

    assert_eq!(pushed, [(0, 3), (3, 6)]);
    assert_eq!(kept, [(0, 5), (5, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 31.),
            (31., 51.),
            (51., 71.),
            (71., 91.),
            (0., 20.),
        ],
    );
}

// 閉じかっこと句点が続くときは、両方が行に入るように詰める。幅100pxの枠では、末尾の「。」が10px、「、」と「」」が4.5pxずつ詰まる。詰めても足りないときは、前の字と一緒に次の行へ送られる。
#[test]
fn run_of_a_closing_bracket_and_a_full_stop_is_kept_on_the_line_by_equal_shares() {
    let (lines, spans) = lines_and_boxes(&text_in(100, "あ、ああ」。あ"));
    let (pushed, _) = lines_and_boxes(&text_in(85, "ああああ」。"));

    assert_eq!(lines, [(0, 6), (6, 7)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 35.5),
            (35.5, 55.5),
            (55.5, 75.5),
            (75.5, 91.),
            (91., 101.),
            (0., 20.),
        ],
    );
    assert_eq!(pushed, [(0, 3), (3, 6)]);
}

// 行の頭の開きかっこは、詰めない。ほかに詰められる約物がなければ、行の頭に来るはずの「。」は、前の字と一緒に次の行へ送られる。
#[test]
fn opening_bracket_at_the_start_of_a_line_is_not_squeezed() {
    let (lines, _) = lines_and_boxes(&text_in(85, "「あああ。"));

    assert_eq!(lines, [(0, 3), (3, 5)]);
}

// 禁則に当たらない所で折り返す行は、約物があっても詰めない。
#[test]
fn line_that_wraps_without_kinsoku_is_not_squeezed() {
    let (lines, spans) = lines_and_boxes(&text_in(85, "あ、あああ"));

    assert_eq!(lines, [(0, 4), (4, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (20., 40.), (40., 60.), (60., 80.), (0., 20.)],
    );
}

// 中黒は、前と後ろの空きを合わせて詰める。幅85pxの枠では、末尾の「。」が10px、「・」が4px詰まる。
#[test]
fn middle_dot_is_squeezed_on_both_sides() {
    let (lines, spans) = lines_and_boxes(&text_in(85, "あ・ああ。"));

    assert_eq!(lines, [(0, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (20., 36.), (36., 56.), (56., 76.), (76., 86.)],
    );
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

fn columns_and_boxes(object: &TextObject) -> (Vec<Ends>, Vec<Span>) {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.vertical().unwrap();
    let columns = (0..geometry.column_count())
        .map(|column| geometry.column_ends(column))
        .collect();
    let end = object.text().encode_utf16().count();
    let boxes = geometry.cell_boxes((0, end));
    (
        columns,
        boxes.iter().map(|edges| (edges.1, edges.2)).collect(),
    )
}

// 縦書きでも、列の頭に来るはずの「。」は、下の空きを落とし、足りない分は列の中の「、」の下の空きを詰めて、列の末尾に残る。高さ86pxの枠では、「。」が10px、「、」が4px詰まる。高さ90pxでは、「。」の空きだけが落ちる。
#[test]
fn full_stop_stays_at_the_end_of_a_column_by_squeezing() {
    let (columns, spans) = columns_and_boxes(&column_in(86, "あ、ああ。あ"));
    let (_, dropped) = columns_and_boxes(&column_in(90, "あ、ああ。あ"));

    assert_eq!(columns, [(0, 5), (5, 6)]);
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
    assert_spans(
        &dropped,
        &[
            (0., 20.),
            (20., 40.),
            (40., 60.),
            (60., 80.),
            (80., 90.),
            (0., 20.),
        ],
    );
}

// 縦書きでも、列の末尾に残るはずの開きかっこは、列の中の約物の空きを詰めて、次の字と一緒に列に残る。高さ86pxの枠では、「、」の下と「「」の上が7pxずつ詰まる。
#[test]
fn opening_bracket_keeps_its_next_character_in_the_column_by_squeezing() {
    let (columns, spans) = columns_and_boxes(&column_in(86, "ああ、「あああ"));

    assert_eq!(columns, [(0, 5), (5, 7)]);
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

// 縦書きで上の空きを詰めた開きかっこは、詰めた分だけ上に描かれ、次の字に重ならない。高さ46pxの枠の「、「あ」では、かっこの枠は13pxから26pxまでで、26pxの横の線の上にインクがない。
#[test]
fn squeezed_opening_bracket_of_a_column_is_drawn_inside_its_box() {
    let text = column_in(46, "、「あ");
    let (columns, spans) = columns_and_boxes(&text);
    let mut picture = Picture::new(200, 60);

    picture.draw_object(&Object::Text(text), 1., &test_font_resources());

    assert_eq!(columns, [(0, 3)]);
    assert_spans(&spans, &[(0., 13.), (13., 26.), (26., 46.)]);
    for x in 150..200 {
        let color = picture.color_at(x, 26);
        assert!(is_near(color, WHITE), "({x}, 26): {color:?}");
    }
}

// 縦書きでも、詰められる約物が列にないときは、小さい「っ」は、前の字と一緒に次の列へ送られる。閉じかっこと句点が続くときは、両方が列に入るように詰める。
#[test]
fn column_pushes_out_what_cannot_be_squeezed_and_keeps_a_run_of_marks() {
    let (pushed, _) = columns_and_boxes(&column_in(86, "ああああっあ"));
    let (kept, spans) = columns_and_boxes(&column_in(100, "あ、ああ」。あ"));

    assert_eq!(pushed, [(0, 3), (3, 6)]);
    assert_eq!(kept, [(0, 6), (6, 7)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 35.),
            (35., 55.),
            (55., 75.),
            (75., 90.),
            (90., 100.),
            (0., 20.),
        ],
    );
}
