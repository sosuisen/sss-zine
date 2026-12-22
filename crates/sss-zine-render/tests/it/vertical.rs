use sss_zine_document::{Frame, Object, TextAlign, WritingMode};
use sss_zine_render::Caret;

use super::support::{
    Ends, Ink, Picture, assert_spans, carets_at, column_in, formatted, is_dark, lines_and_spans,
    test_font_resources, text_object,
};

fn columns_of(height: i64, text: &str) -> Vec<Ends> {
    lines_and_spans(&column_in(height, text)).0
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

// 禁則に当たる字がなければ、縦書きの字は、列に入るだけ並んでから次の列へ送られる。列より長い英字の単語は、単語の途中で折り返す。
#[test]
fn column_without_marks_wraps_after_as_many_characters_as_fit() {
    assert_eq!(columns_of(50, "あああああ"), [(0, 2), (2, 4), (4, 5)]);
    assert_eq!(columns_of(50, "aaaaaaaa"), [(0, 4), (4, 8)]);
}

// 縦書きでも、英字の単語は途中で切らずに、次の列へ送る。単語が列より長いときだけ、単語の途中で折り返す。
#[test]
fn latin_word_in_a_column_moves_to_the_next_column_as_a_whole() {
    assert_eq!(columns_of(50, "あAbcい"), [(0, 1), (1, 4), (4, 5)]);
    assert_eq!(columns_of(30, "Abc"), [(0, 2), (2, 3)]);
}

// 縦書きでも、列より長い単語は、前の列に1字しか入らないときは、次の列に送られたあと、単語の中で、列に入るだけの字ごとに折り返す。
#[test]
fn word_longer_than_a_column_wraps_inside_the_word() {
    assert_eq!(
        columns_of(50, "ab abcdefghij kl"),
        [(0, 3), (3, 7), (7, 11), (11, 16)]
    );
}

// 縦書きでも、「-」や「/」でつないだ単語は、その記号のあとで折り返す。
#[test]
fn word_with_a_hyphen_or_a_slash_in_a_column_wraps_after_the_mark() {
    assert_eq!(columns_of(46, "aa-bb cc"), [(0, 3), (3, 6), (6, 8)]);
    assert_eq!(columns_of(46, "aa/bb cc"), [(0, 3), (3, 6), (6, 8)]);
}

// 縦書きでも、列の末尾の空白は、枠より長く続いても、次の列へ送らない。枠の外へ出る空白の箱は、枠の下の端からフォントサイズ1つ分だけ下の所で止まる。キャレットも、そこより下へは行かない。
#[test]
fn trailing_spaces_longer_than_the_column_stay_on_it_and_stop_at_the_edge() {
    let text = column_in(60, &format!("あ{}い", " ".repeat(20)));
    let resources = test_font_resources();
    let layout = resources.text_layout(&text, 1.);
    let geometry = layout.geometry();

    let (columns, spans) = lines_and_spans(&text);
    let end_of_first = Caret {
        index: 21,
        is_upstream: true,
    };

    assert_eq!(columns, [(0, 21), (21, 22)]);
    assert!((geometry.caret_offset(end_of_first) - 80.).abs() < 0.01);
    assert!(spans.iter().all(|span| span.1 <= 80.01), "{spans:?}");
}

// 縦書きの文字の間隔は、横書きと同じに、字の上と下に半分ずつ足される。10%なら、列の最初の字は1px下から始まり、字と字の間が2px空く。中央揃えと下揃えでも、列の最後の字のあとに、半分の1pxが残る。-10%なら、字の箱は1pxずつ上下にはみ出して重なる。
#[test]
fn letter_spacing_of_a_column_is_half_before_and_half_after_each_character() {
    let spans =
        |align, spacing| lines_and_spans(&formatted(column_in(100, "あいう"), align, spacing)).1;

    assert_spans(
        &spans(TextAlign::Left, 10),
        &[(1., 21.), (23., 43.), (45., 65.)],
    );
    assert_spans(
        &spans(TextAlign::Center, 10),
        &[(18., 38.), (40., 60.), (62., 82.)],
    );
    assert_spans(
        &spans(TextAlign::Right, 10),
        &[(35., 55.), (57., 77.), (79., 99.)],
    );
    assert_spans(
        &spans(TextAlign::Left, -10),
        &[(-1., 19.), (17., 37.), (35., 55.)],
    );
}

// 縦書きでも、字間を広げると、「fi」は合字にならず、2つの字として並ぶ。
#[test]
fn letter_spacing_splits_a_ligature_in_a_column() {
    let (_, spans) = lines_and_spans(&formatted(column_in(100, "fi"), TextAlign::Left, 10));

    assert_spans(&spans, &[(1., 11.44), (13.44, 19.58)]);
}

// 縦書きでも、字間を狭めると、「fi」は合字にならず、2つの字として並ぶ。字の長さは、字間を広げたときと同じである。
#[test]
fn negative_letter_spacing_splits_a_ligature_in_a_column() {
    let lengths = |spacing: i32| -> Vec<f32> {
        let (_, spans) =
            lines_and_spans(&formatted(column_in(100, "fi"), TextAlign::Left, spacing));
        spans.iter().map(|span| span.1 - span.0).collect()
    };

    let (narrow, wide) = (lengths(-10), lengths(10));

    assert_eq!(narrow.len(), wide.len());
    assert!(
        narrow.iter().zip(&wide).all(|(a, b)| (a - b).abs() < 0.01),
        "{narrow:?} {wide:?}"
    );
}

// 縦書きの列に入るかどうかは、字の上と下の間隔を含めた長さで決まる。高さ65pxの枠では、間隔が10%の20pxの字は、3つで66pxになるので、2つで折り返す。
#[test]
fn column_with_letter_spacing_wraps_by_the_length_with_the_spacing() {
    let text = formatted(column_in(65, "あいうえ"), TextAlign::Left, 10);

    assert_eq!(lines_and_spans(&text).0, [(0, 2), (2, 4)]);
}

// 縦書きのキャレットと選択の四角は、間隔を含まない字の箱に合う。間隔が10%なら、2字目の前のキャレットは23pxに立ち、3字の選択の四角は、1pxから65pxまでである。
#[test]
fn caret_and_selection_of_a_column_follow_the_letter_spacing() {
    let resources = test_font_resources();
    let layout = resources.text_layout(
        &formatted(column_in(100, "あいう"), TextAlign::Left, 10),
        1.,
    );
    let geometry = layout.geometry();

    let boxes = geometry.selection_boxes((0, 3));

    assert!((geometry.caret_offset(Caret::at(1)) - 23.).abs() < 0.01);
    assert_eq!(boxes.len(), 1);
    assert!((boxes[0].1 - 1.).abs() < 0.01, "{boxes:?}");
    assert!((boxes[0].3 - 65.).abs() < 0.01, "{boxes:?}");
}

pub(super) fn ink_sizes(mode: WritingMode, text: &str) -> Vec<(i32, i32)> {
    let object = text_object(1, Frame::whole(0, 0, 200, 200), 40, mode, text);
    let resources = test_font_resources();
    let end = text.encode_utf16().count();
    let boxes = resources
        .text_layout(&object, 1.)
        .geometry()
        .cell_boxes((0, end));
    let mut picture = Picture::new(200, 200);
    picture.draw_object(&Object::Text(object), 1., &resources);
    boxes
        .iter()
        .map(|edges| {
            let (left, top) = (edges.0.round() as i32, edges.1.round() as i32);
            let (right, bottom) = (edges.2.round() as i32, edges.3.round() as i32);
            let mut ink: Option<Ink> = None;
            for y in top.max(0)..bottom.min(200) {
                for x in left.max(0)..right.min(200) {
                    if !is_dark(picture.color_at(x, y)) {
                        continue;
                    }
                    let ink = ink.get_or_insert(Ink {
                        left: x,
                        top: y,
                        right: x + 1,
                        bottom: y + 1,
                    });
                    ink.left = ink.left.min(x);
                    ink.right = ink.right.max(x + 1);
                    ink.bottom = ink.bottom.max(y + 1);
                }
            }
            ink.map_or((0, 0), |ink| (ink.width(), ink.height()))
        })
        .collect()
}

pub(super) fn assert_same_size(actual: (i32, i32), expected: (i32, i32)) {
    assert!(
        (actual.0 - expected.0).abs() <= 1 && (actual.1 - expected.1).abs() <= 1,
        "{actual:?}, expected {expected:?}"
    );
}

// 縦書きでは、英字は右に90度回って横に寝るが、英字の単語のあとの日本語の字は、立ったままである。「L」の絵は、横書きの幅と高さが入れ替わり、単語のあとの「一」の絵は、横書きと同じ幅と高さである。
#[test]
fn japanese_character_after_a_latin_word_stays_upright_while_the_letters_lie_sideways() {
    let flat = ink_sizes(WritingMode::HorizontalTb, "L一");
    let column = ink_sizes(WritingMode::VerticalRl, "L L一");

    let (letter, bar) = (flat[0], flat[1]);
    assert!(letter.1 >= letter.0 + 4, "{letter:?}");
    assert!(bar.0 >= bar.1 + 4, "{bar:?}");
    assert_same_size(column[0], (letter.1, letter.0));
    assert_same_size(column[2], (letter.1, letter.0));
    assert_same_size(column[3], bar);
}

// 縦書きで、英字のあとの字に付く幅のない字（異体字セレクターのU+FE0F、ゼロ幅接合子のU+200D）は、自分の箱を持たない。書記素の箱はフォントサイズ1つ分で、次の字はそのすぐ下に来る。
#[test]
fn zero_width_character_after_a_latin_letter_makes_no_box_of_its_own_in_a_column() {
    for text in ["A\u{2764}\u{FE0F}B", "Aあ\u{200D}B"] {
        let (_, spans) = lines_and_spans(&column_in(200, text));

        assert_spans(&spans, &[(0., 13.86), (13.86, 33.86), (33.86, 45.82)]);
    }
}

// 縦書きの点は、その点のある列の、近い方の字の境目になる。左の列の上の点は、2列目に入る。列は、右の端、中央、左の端を持つ。幅200pxの枠の20pxの字の1列目では、200px、185px、170pxで、2列目では、30pxずつ左である。
#[test]
fn point_in_the_left_column_is_in_the_second_column_and_a_column_has_its_edges() {
    let text = column_in(45, "あいうえ");
    let resources = test_font_resources();
    let layout = resources.text_layout(&text, 1.);
    let geometry = layout.geometry();

    let carets = carets_at(&text, &[(185., 25.), (155., 25.), (155., 5.)]);

    assert_eq!(carets, [Caret::at(1), Caret::at(3), Caret::at(2)]);
    assert_eq!(geometry.line_edges(0), (200., 185., 170.));
    assert_eq!(geometry.line_edges(1), (170., 155., 140.));
}

// 縦書きで、1つの束に進む字形が2つあるときは、選択の四角と下線が、束の字形のすべてを覆う。テスト用のフォントにタイ語の字形はないので、前に字のない「ำ」は、7.28pxの字形2つが進む1つの束になり、印は列の頭から14.56pxまでである。
#[test]
fn selection_and_underline_cover_every_glyph_of_a_cluster_in_a_column() {
    let resources = test_font_resources();
    let layout = resources.text_layout(&column_in(200, "\u{0E33}い"), 1.);
    let geometry = layout.geometry();

    let boxes = geometry.selection_boxes((0, 1));
    let underlines = geometry.underlines((0, 1));

    assert_eq!(boxes.len(), 1);
    assert!(boxes[0].1.abs() < 0.01, "{boxes:?}");
    assert!((boxes[0].3 - 14.56).abs() < 0.01, "{boxes:?}");
    let top = underlines
        .iter()
        .map(|line| line.1)
        .fold(f32::MAX, f32::min);
    let bottom = underlines
        .iter()
        .map(|line| line.3)
        .fold(f32::MIN, f32::max);
    assert!(
        top.abs() < 0.01 && (bottom - 14.56).abs() < 0.01,
        "{underlines:?}"
    );
}

// 縦書きで、1つの字の2つの字形の間では、列を分けない。単独の「ำ」の2つの字形は7.28pxずつで、高さ10pxの枠では2つ目が入らないが、字をまとめて1つの列に置く。
#[test]
fn column_does_not_break_between_the_glyphs_of_one_character() {
    assert_eq!(columns_of(10, "\u{0E33}"), [(0, 1)]);
}

// 縦書きでも、空白のあとの「。」は列の頭に置かない。前の字を連れて次の列へ送る。
#[test]
fn full_stop_after_a_space_does_not_start_a_column() {
    assert_eq!(columns_of(90, "ああああ 。"), [(0, 3), (3, 6)]);
}

// 縦書きで、字の高さの和が枠の高さとちょうど同じ列は、折り返さない。高さ40pxの枠に、20pxの字が2つ入る。
#[test]
fn column_exactly_as_long_as_the_frame_does_not_wrap() {
    assert_eq!(columns_of(40, "ああ"), [(0, 2)]);
}
