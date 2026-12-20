use sss_zine_document::{Frame, LetterSpacing, TextAlign, TextFormat, TextObject, WritingMode};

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

fn with_format(mut text: TextObject, change: impl FnOnce(&mut TextFormat)) -> TextObject {
    let mut format = text.format();
    change(&mut format);
    text.set_format(format);
    text
}

// テスト用のフォントだけを持つリソースでは、20pxの字の1行の高さは、どの機械でも30pxである。2行では60pxである。
#[test]
fn line_of_the_test_font_is_30px_high_at_20px() {
    let resources = test_font_resources();

    let one = resources.text_layout(&text_in(100, "あ"), 1.).height();
    let two = resources.text_layout(&text_in(100, "あ\nA"), 1.).height();

    assert_eq!((one, two), (30., 60.));
}

type CellBox = (f32, f32, f32, f32);

fn boxes_of(object: &TextObject) -> Vec<CellBox> {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let end = object.text().encode_utf16().count();
    layout.horizontal().unwrap().cell_boxes((0, end))
}

fn assert_boxes(actual: &[CellBox], expected: &[CellBox]) {
    let is_near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let is_same = actual.len() == expected.len()
        && actual.iter().zip(expected).all(|(a, b)| {
            is_near(a.0, b.0) && is_near(a.1, b.1) && is_near(a.2, b.2) && is_near(a.3, b.3)
        });
    assert!(is_same, "{actual:?}, expected {expected:?}");
}

// 日本語の字は、字ごとに折り返す。幅60pxの枠に20pxの字を5つ入れると、3字と2字の2行になり、字の枠は、左から20pxずつ、行ごとに30pxずつ並ぶ。
#[test]
fn japanese_characters_wrap_one_by_one_and_have_boxes_of_their_advance() {
    let boxes = boxes_of(&text_in(60, "あいうえお"));

    assert_boxes(
        &boxes,
        &[
            (0., 0., 20., 30.),
            (20., 0., 40., 30.),
            (40., 0., 60., 30.),
            (0., 30., 20., 60.),
            (20., 30., 40., 60.),
        ],
    );
}

fn lines_of(object: &TextObject) -> Vec<(usize, usize)> {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    let geometry = layout.horizontal().unwrap();
    (0..geometry.line_count())
        .map(|line| geometry.line_ends(line))
        .collect()
}

// 英語の文字は、単語の間で折り返す。行に入りきらない単語は、丸ごと次の行に送られ、単語の前の空白は、前の行の末尾に残る。
#[test]
fn english_text_wraps_between_words() {
    let lines = lines_of(&text_in(60, "aa bb cc dd"));

    assert_eq!(lines, [(0, 6), (6, 11)]);
}

// 右揃えの行は、行の末尾の空白を数えずに、右に寄る。字は、折り返しの幅（枠の幅より1px広い）の右の端で終わり、空白は、その外に出る。
#[test]
fn right_aligned_line_ends_at_its_last_character_and_not_at_its_last_space() {
    let text = with_format(text_in(100, "あい "), |format| {
        format.align = TextAlign::Right;
    });

    let boxes = boxes_of(&text);

    assert_boxes(
        &boxes,
        &[
            (61., 0., 81., 30.),
            (81., 0., 101., 30.),
            (101., 0., 106.8, 30.),
        ],
    );
}

// ハイフンでつないだ単語は、ハイフンのあとで折り返す。
#[test]
fn word_with_a_hyphen_wraps_after_the_hyphen() {
    let lines = lines_of(&text_in(45, "aa-bb cc"));

    assert_eq!(lines, [(0, 3), (3, 6), (6, 8)]);
}

// 両端揃えでは、折り返した行の単語の間の空白が広がり、行の最後の字が、折り返しの幅の右の端で終わる。段落の最後の行は、広がらない。
#[test]
fn justified_line_widens_its_spaces_but_the_last_line_does_not() {
    let text = with_format(text_in(110, "ああ いい うう"), |format| {
        format.align = TextAlign::Justify;
    });

    let boxes = boxes_of(&text);

    assert_boxes(
        &boxes,
        &[
            (0., 0., 20., 30.),
            (20., 0., 40., 30.),
            (65.2, 0., 71., 30.),
            (71., 0., 91., 30.),
            (91., 0., 111., 30.),
            (111., 0., 116.8, 30.),
            (0., 30., 20., 60.),
            (20., 30., 40., 60.),
        ],
    );
}

// 字間を広げると、「fi」は合字にならず、2つの字として並ぶ。字は、字間の半分だけ右から始まり、字と字の間が、字間の分だけ空く。
#[test]
fn letter_spacing_splits_a_ligature_and_puts_half_of_it_before_the_line() {
    let text = with_format(text_in(100, "fi"), |format| {
        format.letter_spacing = LetterSpacing::new(10).unwrap();
    });

    let boxes = boxes_of(&text);

    assert_boxes(&boxes, &[(1., 0., 11.44, 30.), (13.44, 0., 19.58, 30.)]);
}
