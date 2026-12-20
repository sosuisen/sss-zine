use sss_zine_document::{Frame, TextAlign, TextObject, WritingMode};
use sss_zine_render::Caret;

use super::support::{test_font_resources, text_object};

type Edges = (f32, f32, f32, f32);

fn text_in(width: i64, text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, width, 100),
        20,
        WritingMode::HorizontalTb,
        text,
    )
}

fn aligned(mut text: TextObject, align: TextAlign) -> TextObject {
    let mut format = text.format();
    format.align = align;
    text.set_format(format);
    text
}

fn caret_bars(object: &TextObject, carets: &[Caret]) -> Vec<Edges> {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.geometry();
    carets
        .iter()
        .map(|caret| geometry.caret_bar(*caret).unwrap())
        .collect()
}

fn assert_edges(actual: &[Edges], expected: &[Edges]) {
    let is_near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let is_same = actual.len() == expected.len()
        && actual.iter().zip(expected).all(|(a, b)| {
            is_near(a.0, b.0) && is_near(a.1, b.1) && is_near(a.2, b.2) && is_near(a.3, b.3)
        });
    assert!(is_same, "{actual:?}, expected {expected:?}");
}

// 横書きのキャレットは、字の左の端に立ち、行の上の端から下の端までの高さを持つ。行の最後の字のあとでは、その字の右の端に立つ。改行のあとでは、次の行の左の端に立つ。
#[test]
fn caret_of_a_horizontal_text_stands_at_the_left_of_its_character_and_is_as_high_as_the_line() {
    let bars = caret_bars(&text_in(100, "あいう\nえ"), &[0, 1, 3, 4, 5].map(Caret::at));

    assert_edges(
        &bars,
        &[
            (0., 0., 0., 30.),
            (20., 0., 20., 30.),
            (60., 0., 60., 30.),
            (0., 30., 0., 60.),
            (20., 30., 20., 60.),
        ],
    );
}

// 行が折り返す所のキャレットは、次の行の頭に立つ。行の末尾にあると印を付けたキャレットは、前の行の最後の字の右に立つ。
#[test]
fn caret_where_a_line_wraps_is_at_the_start_of_the_next_line_unless_it_is_upstream() {
    let upstream = Caret {
        index: 3,
        is_upstream: true,
    };

    let bars = caret_bars(&text_in(60, "あいうえお"), &[Caret::at(3), upstream]);

    assert_edges(&bars, &[(0., 30., 0., 60.), (60., 0., 60., 30.)]);
}

// 字のない行のキャレットは、揃えに従う。幅100pxの枠（折り返しの幅は101px）では、左揃えで左の端、中央揃えで中央、右揃えで右の端に立つ。字のないテキストでも、1行分の高さを持つ。
#[test]
fn caret_of_an_empty_line_follows_the_alignment() {
    let bar_at = |align| caret_bars(&aligned(text_in(100, ""), align), &[Caret::at(0)])[0];

    assert_edges(
        &[
            bar_at(TextAlign::Left),
            bar_at(TextAlign::Center),
            bar_at(TextAlign::Right),
            bar_at(TextAlign::Justify),
        ],
        &[
            (0., 0., 0., 30.),
            (50.5, 0., 50.5, 30.),
            (101., 0., 101., 30.),
            (0., 0., 0., 30.),
        ],
    );
}

fn carets_at(object: &TextObject, points: &[(f32, f32)]) -> Vec<Caret> {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    points
        .iter()
        .map(|point| layout.geometry().index_at(*point))
        .collect()
}

fn upstream(index: usize) -> Caret {
    Caret {
        index,
        is_upstream: true,
    }
}

// 横書きの字の上の点は、近い方の字の境目になる。行の左の外は行の頭、右の外は行の末尾になる。折り返した行の末尾は、次の行の頭と同じ位置なので、行の末尾の印が付く。
#[test]
fn point_in_a_horizontal_text_is_the_nearest_place_between_characters_of_its_line() {
    let text = text_in(60, "あいうえお\nか");

    let carets = carets_at(
        &text,
        &[(25., 10.), (35., 10.), (-5., 40.), (90., 10.), (90., 40.)],
    );

    assert_eq!(
        carets,
        [
            Caret::at(1),
            Caret::at(2),
            Caret::at(3),
            upstream(3),
            upstream(5)
        ]
    );
}

// 最初の行より上の点は最初の行の、最後の行より下の点は最後の行の、同じ横の位置の境目になる。
#[test]
fn point_above_the_first_line_or_below_the_last_line_is_in_that_line() {
    let text = text_in(60, "あいうえお\nか");

    let carets = carets_at(&text, &[(25., -10.), (25., 200.)]);

    assert_eq!(carets, [Caret::at(1), upstream(7)]);
}

fn selection_of(object: &TextObject, ends: (usize, usize)) -> Vec<Edges> {
    let resources = test_font_resources();
    resources
        .text_layout(object, 1.)
        .geometry()
        .selection_boxes(ends)
}

// 横書きの選択は、行ごとに1つの四角になる。四角は、選んだ最初の字の左から最後の字の右まで、行の上から下までである。折り返した行と改行で分かれた行が混ざっても同じである。
#[test]
fn selection_of_a_horizontal_text_is_one_box_for_each_line() {
    let boxes = selection_of(&text_in(60, "あいうえお\nか"), (7, 1));

    assert_edges(
        &boxes,
        &[
            (20., 0., 60., 30.),
            (0., 30., 40., 60.),
            (0., 60., 20., 90.),
        ],
    );
}

// 字のない行は、選択の中にあっても四角を持たない。選択の両端が同じ位置なら、四角はない。
#[test]
fn empty_line_and_an_empty_range_have_no_selection_box() {
    let text = text_in(60, "あ\n\nい");

    assert_edges(
        &selection_of(&text, (0, 4)),
        &[(0., 0., 20., 30.), (0., 60., 20., 90.)],
    );
    assert_edges(&selection_of(&text, (4, 4)), &[]);
}

// 変換中の字の下線は、横書きでは、字の左から右まで、ベースラインの少し下に引く。縦書きでは、字の右の辺に沿って、字の上から下まで引く。どちらも、太さのない線として返す。
#[test]
fn underline_of_a_character_runs_below_its_baseline_or_along_its_right_edge() {
    let resources = test_font_resources();
    let horizontal = resources.text_layout(&text_in(60, "あい"), 1.);
    let upright = text_object(
        2,
        Frame::whole(0, 0, 200, 60),
        20,
        WritingMode::VerticalRl,
        "あい",
    );
    let vertical = resources.text_layout(&upright, 1.);

    assert_edges(
        &horizontal.geometry().underlines((0, 2)),
        &[(0., 24., 20., 24.), (20., 24., 40., 24.)],
    );
    assert_edges(
        &vertical.geometry().underlines((1, 2)),
        &[(195., 20., 195., 40.)],
    );
}
