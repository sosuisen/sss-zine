use sss_zine_document::{TextAlign, TextObject};
use sss_zine_render::Caret;

use super::support::{
    aligned, assert_spans, column_in, lines_and_spans, test_font_resources, text_in,
};

fn justified(text: TextObject) -> TextObject {
    aligned(text, TextAlign::Justify)
}

// 追い出しで短くなった行は、左揃え、中央揃え、右揃えでは広げない。短いまま、ほかの行と同じに揃える。均等配置では、字の間を同じだけ広げて、行の最後の字が枠の右の端で終わる。幅85pxの枠の「ああああっあ」の1行目は、60pxである。
#[test]
fn line_shortened_by_pushing_out_stays_short_unless_the_text_is_justified() {
    let first_line = |align| {
        let (lines, spans) = lines_and_spans(&aligned(text_in(85, "ああああっあ"), align));
        assert_eq!(lines, [(0, 3), (3, 6)], "{align:?}");
        spans[..3].to_vec()
    };

    assert_spans(
        &first_line(TextAlign::Left),
        &[(0., 20.), (20., 40.), (40., 60.)],
    );
    assert_spans(
        &first_line(TextAlign::Center),
        &[(12.5, 32.5), (32.5, 52.5), (52.5, 72.5)],
    );
    assert_spans(
        &first_line(TextAlign::Right),
        &[(25., 45.), (45., 65.), (65., 85.)],
    );
    assert_spans(
        &first_line(TextAlign::Justify),
        &[(0., 20.), (32.5, 52.5), (65., 85.)],
    );
}

// 均等配置では、禁則に当たらない所で折り返した行も、かなとかなの間を広げて、枠の右の端で終わる。段落の最後の行は、広げない。幅70pxの枠の「あああああ」では、1行目の3字の間が5pxずつ空く。
#[test]
fn justified_line_widens_between_kana_but_the_last_line_does_not() {
    let (lines, spans) = lines_and_spans(&justified(text_in(70, "あああああ")));

    assert_eq!(lines, [(0, 3), (3, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (25., 45.), (50., 70.), (0., 20.), (20., 40.)],
    );
}

// 均等配置でも、改行で終わる行は、広げない。
#[test]
fn justified_line_that_ends_with_a_line_break_is_not_widened() {
    let (lines, spans) = lines_and_spans(&justified(text_in(70, "ああ\nあああああ")));

    assert_eq!(lines[0], (0, 2));
    assert_spans(&spans[..2], &[(0., 20.), (20., 40.)]);
}

// 広げるときも、開くかっこはその次の字から離れない。長音の前は開く。幅105pxの枠の「あ「かーあっあ」では、1行目の空きの25pxは、「あ」と「「」の間と、「か」と「ー」の間に、12.5pxずつ入る。
#[test]
fn widening_keeps_the_marks_next_to_their_characters() {
    let (lines, spans) = lines_and_spans(&justified(text_in(105, "あ「かーあっあ")));

    assert_eq!(lines, [(0, 4), (4, 7)]);
    assert_spans(
        &spans[..4],
        &[(0., 20.), (32.5, 52.5), (52.5, 72.5), (85., 105.)],
    );
}

// 小さいかな、長音、繰り返しの記号の前は、広げるときに開く。句読点と閉じるかっこの前は、開かない。幅90pxの枠の「あっあああ」では、1行目の空きの10pxは、3つの字の間に同じだけ入る。「あ。あああ」では、「。」のあとの2つの間に5pxずつ入る。
#[test]
fn gap_before_a_small_kana_or_a_sound_mark_opens_but_the_gap_before_punctuation_does_not() {
    for text in ["あっあああ", "あーあああ", "あ々あああ"] {
        let (lines, spans) = lines_and_spans(&justified(text_in(90, text)));

        assert_eq!(lines, [(0, 4), (4, 5)], "{text}");
        assert_spans(
            &spans[..4],
            &[(0., 20.), (23.33, 43.33), (46.67, 66.67), (70., 90.)],
        );
    }
    for text in ["あ。あああ", "あ」あああ", "あ゛あああ"] {
        let (_, spans) = lines_and_spans(&justified(text_in(90, text)));

        assert_spans(
            &spans[..4],
            &[(0., 20.), (20., 40.), (45., 65.), (70., 90.)],
        );
    }
}

// 英語の単語のある行は、先に単語の間の空白を、1つにつきフォントサイズの半分まで広げる。残りは、字の間に分ける。単語の中は、広げない。幅125pxの枠の「aa bb あああっあ」では、2つの空白が10pxずつ広がり、残りの8.36pxが「あ」と「あ」の間に入る。広げた分は、空白の箱に入る。
#[test]
fn widening_uses_the_word_spaces_first() {
    let (lines, spans) = lines_and_spans(&justified(text_in(125, "aa bb あああっあ")));

    assert_eq!(lines, [(0, 8), (8, 11)]);
    assert_spans(
        &spans[..8],
        &[
            (0., 10.96),
            (10.96, 21.92),
            (21.92, 37.72),
            (37.72, 49.28),
            (49.28, 60.84),
            (60.84, 76.64),
            (76.64, 96.64),
            (105., 125.),
        ],
    );
}

// 英語の単語だけの行は、広げてよい字の間がないので、単語の間の空白が、フォントサイズの半分を超えて広がり、行は枠の右の端で終わる。幅70pxの枠の「aa bb cc dd」では、1行目の空白が19.16px広がる。空白の箱は、前の単語のすぐあとから、次の単語のすぐ前までである。行の末尾の空白は広がらず、枠の右の端のあとに続く。
#[test]
fn word_spaces_take_everything_when_no_other_gap_may_open() {
    let (lines, spans) = lines_and_spans(&justified(text_in(70, "aa bb cc dd")));

    assert_eq!(lines, [(0, 6), (6, 11)]);
    assert_spans(
        &spans[..6],
        &[
            (0., 10.96),
            (10.96, 21.92),
            (21.92, 46.88),
            (46.88, 58.44),
            (58.44, 70.),
            (70., 75.8),
        ],
    );
}

// 広げられる所のない行は、均等配置でも短いままである。幅100pxの枠の「bb aaaaaaっあ」では、1行目の「bb」は動かない。
#[test]
fn line_of_one_word_stays_short() {
    let (lines, spans) = lines_and_spans(&justified(text_in(100, "bb aaaaaaっあ")));

    assert_eq!(lines, [(0, 3), (3, 10), (10, 11)]);
    assert_spans(&spans[..2], &[(0., 11.56), (11.56, 23.12)]);
}

// キャレットと選択の四角は、広げた字の位置に合う。2字目の前のキャレットは32.5pxに立ち、1行目の選択の四角は、枠の右の端の85pxまで続く。
#[test]
fn caret_and_selection_follow_the_widened_characters() {
    let resources = test_font_resources();
    let layout = resources.text_layout(&justified(text_in(85, "ああああっあ")), 1.);
    let geometry = layout.geometry();

    let bar = geometry.caret_bar(Caret::at(1)).unwrap();
    let boxes = geometry.selection_boxes((0, 3));

    assert!((bar.0 - 32.5).abs() < 0.01, "{bar:?}");
    assert_eq!(boxes.len(), 1);
    assert!(boxes[0].0.abs() < 0.01, "{boxes:?}");
    assert!((boxes[0].2 - 85.).abs() < 0.01, "{boxes:?}");
}

// 縦書きの揃えは、列の向きに効く。高さ100pxの枠の3字の列は、左揃えで上から、中央揃えで枠の高さの中央に、右揃えで下の端に並ぶ。均等配置の最後の列は、上から並ぶ。
#[test]
fn alignment_of_a_vertical_text_works_along_the_column() {
    let column = |align| lines_and_spans(&aligned(column_in(100, "あああ"), align)).1;

    assert_spans(
        &column(TextAlign::Left),
        &[(0., 20.), (20., 40.), (40., 60.)],
    );
    assert_spans(
        &column(TextAlign::Center),
        &[(20., 40.), (40., 60.), (60., 80.)],
    );
    assert_spans(
        &column(TextAlign::Right),
        &[(40., 60.), (60., 80.), (80., 100.)],
    );
    assert_spans(
        &column(TextAlign::Justify),
        &[(0., 20.), (20., 40.), (40., 60.)],
    );
}

// 縦書きの均等配置では、折り返した列の字の間を広げて、列の最後の字が枠の下の端で終わる。最後の列と、改行で終わる列は、広げない。
#[test]
fn justified_column_is_widened_but_the_last_column_and_a_column_before_a_line_break_are_not() {
    let (columns, spans) = lines_and_spans(&justified(column_in(70, "あああああ")));
    let (_, broken) = lines_and_spans(&justified(column_in(70, "ああ\nあああああ")));

    assert_eq!(columns, [(0, 3), (3, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (25., 45.), (50., 70.), (0., 20.), (20., 40.)],
    );
    assert_spans(&broken[..2], &[(0., 20.), (20., 40.)]);
}

// 縦書きでも、追い出しで短くなった列は、均等配置のときだけ広げる。高さ85pxの枠の「ああああっあ」の1列目は、左揃えで上から60pxまで、右揃えで下の端まで、均等配置で上から下までに並ぶ。
#[test]
fn column_shortened_by_pushing_out_stays_short_unless_the_text_is_justified() {
    let first_column = |align| {
        let (columns, spans) = lines_and_spans(&aligned(column_in(85, "ああああっあ"), align));
        assert_eq!(columns, [(0, 3), (3, 6)], "{align:?}");
        spans[..3].to_vec()
    };

    assert_spans(
        &first_column(TextAlign::Left),
        &[(0., 20.), (20., 40.), (40., 60.)],
    );
    assert_spans(
        &first_column(TextAlign::Right),
        &[(25., 45.), (45., 65.), (65., 85.)],
    );
    assert_spans(
        &first_column(TextAlign::Justify),
        &[(0., 20.), (32.5, 52.5), (65., 85.)],
    );
}

// 縦書きの均等配置でも、開くかっこは次の字から離れず、長音の前は開く。英字の単語の中は広がらず、単語の間の空白が先に広がる。ほかに広げる所がなければ、空白が残りをすべて取る。
#[test]
fn justified_column_keeps_marks_and_words_together() {
    let (_, marks) = lines_and_spans(&justified(column_in(105, "あ「かーあっあ")));
    let (columns, spans) = lines_and_spans(&justified(column_in(125, "aa bb あああっあ")));
    let (words, spaces) = lines_and_spans(&justified(column_in(70, "aa bb cc dd")));

    assert_spans(
        &marks[..4],
        &[(0., 20.), (32.5, 52.5), (52.5, 72.5), (85., 105.)],
    );
    assert_eq!(columns, [(0, 8), (8, 11)]);
    assert_spans(
        &spans[2..8],
        &[
            (21.92, 37.72),
            (37.72, 49.28),
            (49.28, 60.84),
            (60.84, 76.64),
            (76.64, 96.64),
            (105., 125.),
        ],
    );
    assert_eq!(words, [(0, 6), (6, 11)]);
    assert_spans(
        &spaces[1..5],
        &[(10.96, 21.92), (21.92, 46.88), (46.88, 58.44), (58.44, 70.)],
    );
}

// 縦書きのキャレット、選択の四角、クリックの位置は、揃えた字の位置に合う。高さ100pxの枠の3字の列では、最初の字の前のキャレットは、中央揃えで上から20px、右揃えで40pxの所に描かれる。上から45pxの所を押すと、中央揃えでは2字目の前に、左揃えでは3字目の前に置かれる。
#[test]
fn caret_selection_and_click_of_a_column_follow_the_alignment() {
    let resources = test_font_resources();
    let layout_of = |align| resources.text_layout(&aligned(column_in(100, "あああ"), align), 1.);
    let (top, center, bottom) = (
        layout_of(TextAlign::Left),
        layout_of(TextAlign::Center),
        layout_of(TextAlign::Right),
    );
    let bar_top =
        |layout: &sss_zine_render::TextLayout| layout.geometry().caret_bar(Caret::at(0)).unwrap().1;

    assert!((bar_top(&center) - 20.).abs() < 0.01);
    assert!((bar_top(&bottom) - 40.).abs() < 0.01);
    let boxes = bottom.geometry().selection_boxes((0, 3));
    assert!((boxes[0].1 - 40.).abs() < 0.01, "{boxes:?}");
    assert!((boxes[0].3 - 100.).abs() < 0.01, "{boxes:?}");
    assert_eq!(center.geometry().index_at((190., 45.)).index, 1);
    assert_eq!(top.geometry().index_at((190., 45.)).index, 2);
}

// 字のない縦書きのテキストのキャレットも、揃えに従う。高さ100pxの枠では、中央揃えで上から50px、右揃えで100pxの所に描かれる。
#[test]
fn caret_of_an_empty_column_follows_the_alignment() {
    let resources = test_font_resources();
    let bar_top = |align| {
        let layout = resources.text_layout(&aligned(column_in(100, ""), align), 1.);
        layout.geometry().caret_bar(Caret::at(0)).unwrap().1
    };

    assert!(bar_top(TextAlign::Left).abs() < 0.01);
    assert!((bar_top(TextAlign::Center) - 50.).abs() < 0.01);
    assert!((bar_top(TextAlign::Right) - 100.).abs() < 0.01);
}

// 均等配置で広げた空白では、単語のあとのキャレットは単語のすぐあとに立ち、空白のあとのキャレットは次の単語のすぐ前に立つ。空白の選択の四角は、広げた空白の全体を覆う。縦書きでも同じである。
#[test]
fn caret_stands_right_after_a_word_and_the_selection_covers_the_widened_space() {
    for text in [text_in(70, "aa bb cc dd"), column_in(70, "aa bb cc dd")] {
        let resources = test_font_resources();
        let layout = resources.text_layout(&justified(text), 1.);
        let geometry = layout.geometry();

        let boxes = geometry.selection_boxes((2, 3));
        let (from, to) = if geometry.is_vertical() {
            (boxes[0].1, boxes[0].3)
        } else {
            (boxes[0].0, boxes[0].2)
        };

        assert!((geometry.caret_offset(Caret::at(2)) - 21.92).abs() < 0.01);
        assert!((geometry.caret_offset(Caret::at(3)) - 46.88).abs() < 0.01);
        assert_eq!(boxes.len(), 1);
        assert_spans(&[(from, to)], &[(21.92, 46.88)]);
    }
}

// 空白が2つ続くときは、広げる分は1つ目の空白にすべて入り、2つ目の空白は広がらない。幅80pxの枠の「aa  aa aaaa」の1行目では、1つ目の空白が24.56px広がる。
#[test]
fn only_the_first_of_two_spaces_in_a_row_is_widened() {
    let (lines, spans) = lines_and_spans(&justified(text_in(80, "aa  aa aaaa")));

    assert_eq!(lines, [(0, 7), (7, 11)]);
    assert_spans(
        &spans[..6],
        &[
            (0., 10.96),
            (10.96, 21.92),
            (21.92, 52.28),
            (52.28, 58.08),
            (58.08, 69.04),
            (69.04, 80.),
        ],
    );
}

// 行に単語の間の空白が2つあるときは、広げる分を2つに等しく分ける。幅80pxの枠の「aa aa aa aaaa」の1行目では、空きの2.64pxが、1.32pxずつ2つの空白に入る。
#[test]
fn two_word_spaces_of_a_line_share_the_room_equally() {
    let (lines, spans) = lines_and_spans(&justified(text_in(80, "aa aa aa aaaa")));

    assert_eq!(lines, [(0, 9), (9, 13)]);
    assert_spans(
        &spans[..8],
        &[
            (0., 10.96),
            (10.96, 21.92),
            (21.92, 29.04),
            (29.04, 40.),
            (40., 50.96),
            (50.96, 58.08),
            (58.08, 69.04),
            (69.04, 80.),
        ],
    );
}

// かなと英字の間も、広げるときに開く。幅70pxの枠の「あaあaああ」の1行目では、空きの8.08pxが、3つの間に同じだけ入る。
#[test]
fn gap_between_a_kana_and_a_latin_letter_opens() {
    let (lines, spans) = lines_and_spans(&justified(text_in(70, "あaあaああ")));

    assert_eq!(lines, [(0, 4), (4, 6)]);
    assert_spans(
        &spans[..4],
        &[(0., 20.), (22.69, 33.65), (36.35, 56.35), (59.04, 70.)],
    );
}

// 全行を広げる両端揃えでは、段落の最後の行も、字の間を広げて、枠の右の端で終わる。幅70pxの枠の「あああああ」では、2行目の2字の間が30px空く。
#[test]
fn line_justified_on_all_lines_widens_the_last_line_too() {
    let (lines, spans) =
        lines_and_spans(&aligned(text_in(70, "あああああ"), TextAlign::JustifyAll));

    assert_eq!(lines, [(0, 3), (3, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (25., 45.), (50., 70.), (0., 20.), (50., 70.)],
    );
}

// 全行を広げる両端揃えでは、1行だけの段落も、改行で終わる行も、枠の右の端まで広げる。1字だけの行は、広げる所がないので、行の頭に置く。
#[test]
fn line_justified_on_all_lines_widens_a_single_line_and_a_line_before_a_line_break() {
    let spans_of = |text| lines_and_spans(&aligned(text_in(70, text), TextAlign::JustifyAll)).1;

    assert_spans(&spans_of("ああ"), &[(0., 20.), (50., 70.)]);
    assert_spans(&spans_of("ああ\nあああああ")[..2], &[(0., 20.), (50., 70.)]);
    assert_spans(&spans_of("あ"), &[(0., 20.)]);
}

// 縦書きでも、全行を広げる両端揃えでは、最後の列も、1列だけの段落も、枠の下の端まで広げる。
#[test]
fn column_justified_on_all_lines_widens_the_last_column_too() {
    let spans_of = |text| lines_and_spans(&aligned(column_in(70, text), TextAlign::JustifyAll)).1;

    assert_spans(
        &spans_of("あああああ"),
        &[(0., 20.), (25., 45.), (50., 70.), (0., 20.), (50., 70.)],
    );
    assert_spans(&spans_of("ああ"), &[(0., 20.), (50., 70.)]);
}

// 全行を広げる両端揃えでは、英語の単語だけの最後の行も、単語の間の空白を広げて、枠の右の端で終わる。幅70pxの枠の「aa bb」では、空白が41.36px広がり、「bb」は枠の右の端で終わる。
#[test]
fn last_line_of_words_justified_on_all_lines_ends_at_the_right_edge() {
    let (lines, spans) = lines_and_spans(&aligned(text_in(70, "aa bb"), TextAlign::JustifyAll));

    assert_eq!(lines, [(0, 5)]);
    assert_spans(
        &spans,
        &[
            (0., 10.96),
            (10.96, 21.92),
            (21.92, 46.88),
            (46.88, 58.44),
            (58.44, 70.),
        ],
    );
}
