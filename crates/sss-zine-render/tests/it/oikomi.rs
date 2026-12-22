use std::ops::Range;

use sss_zine_document::{Object, TextAlign};

use super::support::{
    Picture, WHITE, aligned, assert_spans, column_in, is_dark, is_near, lines_and_spans,
    test_font_resources, text_in,
};

fn has_ink(picture: &mut Picture, columns: Range<i32>, rows: Range<i32>) -> bool {
    columns
        .flat_map(|x| rows.clone().map(move |y| (x, y)))
        .any(|(x, y)| is_dark(picture.color_at(x, y)))
}

// 行の頭に来るはずの「。」は、その後ろ半分の空きを落とせば行に入るときは、行の末尾に残る（追い込み）。幅90pxの枠では、「。」の枠は80pxから90pxまでになり、ほかの字は動かない。
#[test]
fn full_stop_stays_at_the_end_of_the_line_when_dropping_its_blank_makes_it_fit() {
    let (lines, spans) = lines_and_spans(&text_in(90, "あ、ああ。あ"));

    assert_eq!(lines, [(0, 5), (5, 6)]);
    assert_spans(
        &spans,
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

// 行の末尾の「。」の空きを落としても足りないときは、行の中の「、」の後ろの空きも詰める。幅85pxの枠では、「。」が10px、「、」が5px詰まり、「。」は行に残る。
#[test]
fn comma_inside_the_line_is_squeezed_when_the_blank_of_the_last_mark_is_not_enough() {
    let (lines, spans) = lines_and_spans(&text_in(85, "あ、ああ。あ"));

    assert_eq!(lines, [(0, 5), (5, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 35.),
            (35., 55.),
            (55., 75.),
            (75., 85.),
            (0., 20.),
        ],
    );
}

// 行の末尾に残るはずの開きかっこは、行の中の約物の空きを詰めれば次の字が入るときは、次の字と一緒に行に残る。幅85pxの枠では、「、」の後ろと「「」の前が7.5pxずつ詰まる。
#[test]
fn opening_bracket_keeps_its_next_character_on_the_line_by_squeezing() {
    let (lines, spans) = lines_and_spans(&text_in(85, "ああ、「あああ"));

    assert_eq!(lines, [(0, 5), (5, 7)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 40.),
            (40., 52.5),
            (52.5, 65.),
            (65., 85.),
            (0., 20.),
            (20., 40.),
        ],
    );
}

// 前の空きを詰めた開きかっこは、詰めた分だけ左に描かれ、次の字に重ならない。幅45pxの枠の「、「あ」では、かっこの枠は12.5pxから25pxまでで、かっこのインクはその枠の中にあり、24pxと25pxの縦の線の上にインクがない。
#[test]
fn squeezed_opening_bracket_is_drawn_inside_its_box() {
    let text = text_in(45, "、「あ");
    let (lines, spans) = lines_and_spans(&text);
    let mut picture = Picture::new(60, 40);

    picture.draw_object(&Object::Text(text), 1., &test_font_resources());

    assert_eq!(lines, [(0, 3)]);
    assert_spans(&spans, &[(0., 12.5), (12.5, 25.), (25., 45.)]);
    assert!(has_ink(&mut picture, 14..24, 0..30));
    for x in [24, 25] {
        for y in 0..30 {
            let color = picture.color_at(x, y);
            assert!(is_near(color, WHITE), "({x}, {y}): {color:?}");
        }
    }
}

// 詰められる約物が行にないときは、行の頭に来るはずの小さい「っ」は、前の字と一緒に次の行へ送られる（追い出し）。行に「、」があり、その空きで足りるときは、「っ」は行に残る。
#[test]
fn small_kana_is_pushed_to_the_next_line_unless_a_mark_of_the_line_can_be_squeezed() {
    let (pushed, _) = lines_and_spans(&text_in(85, "ああああっあ"));
    let (kept, spans) = lines_and_spans(&text_in(90, "あ、ああっあ"));

    assert_eq!(pushed, [(0, 3), (3, 6)]);
    assert_eq!(kept, [(0, 5), (5, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 30.),
            (30., 50.),
            (50., 70.),
            (70., 90.),
            (0., 20.),
        ],
    );
}

// 閉じかっこと句点が続くときは、両方が行に入るように詰める。幅100pxの枠では、末尾の「。」が10px、「、」と「」」が5pxずつ詰まる。詰めても足りないときは、前の字と一緒に次の行へ送られる。
#[test]
fn run_of_a_closing_bracket_and_a_full_stop_is_kept_on_the_line_by_equal_shares() {
    let (lines, spans) = lines_and_spans(&text_in(100, "あ、ああ」。あ"));
    let (pushed, _) = lines_and_spans(&text_in(85, "ああああ」。"));

    assert_eq!(lines, [(0, 6), (6, 7)]);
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
    assert_eq!(pushed, [(0, 3), (3, 6)]);
}

// 行の頭の開きかっこは、詰めない。ほかに詰められる約物がなければ、行の頭に来るはずの「。」は、前の字と一緒に次の行へ送られる。
#[test]
fn opening_bracket_at_the_start_of_a_line_is_not_squeezed() {
    let (lines, _) = lines_and_spans(&text_in(85, "「あああ。"));

    assert_eq!(lines, [(0, 3), (3, 5)]);
}

// 禁則に当たらない所で折り返す行は、約物があっても詰めない。
#[test]
fn line_that_wraps_without_kinsoku_is_not_squeezed() {
    let (lines, spans) = lines_and_spans(&text_in(85, "あ、あああ"));

    assert_eq!(lines, [(0, 4), (4, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (20., 40.), (40., 60.), (60., 80.), (0., 20.)],
    );
}

// 中黒は、前と後ろの空きを合わせて詰める。幅85pxの枠では、末尾の「。」が10px、「・」が5px詰まる。
#[test]
fn middle_dot_is_squeezed_on_both_sides() {
    let (lines, spans) = lines_and_spans(&text_in(85, "あ・ああ。"));

    assert_eq!(lines, [(0, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (20., 35.), (35., 55.), (55., 75.), (75., 85.)],
    );
}

// 縦書きでも、列の頭に来るはずの「。」は、下の空きを落とし、足りない分は列の中の「、」の下の空きを詰めて、列の末尾に残る。高さ86pxの枠では、「。」が10px、「、」が4px詰まる。高さ90pxでは、「。」の空きだけが落ちる。
#[test]
fn full_stop_stays_at_the_end_of_a_column_by_squeezing() {
    let (columns, spans) = lines_and_spans(&column_in(86, "あ、ああ。あ"));
    let (_, dropped) = lines_and_spans(&column_in(90, "あ、ああ。あ"));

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
    let (columns, spans) = lines_and_spans(&column_in(86, "ああ、「あああ"));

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
    let (columns, spans) = lines_and_spans(&text);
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
    let (pushed, _) = lines_and_spans(&column_in(86, "ああああっあ"));
    let (kept, spans) = lines_and_spans(&column_in(100, "あ、ああ」。あ"));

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

// 前と後ろの空きを詰めた中黒は、詰めた分の半分だけ左に描かれ、点は枠の真ん中に残る。幅85pxの枠の「あ・ああ。」では、中黒の枠は20pxから35pxまでで、点のインクは27pxの縦の線の上にあり、25pxと29pxの線の上にはない。
#[test]
fn squeezed_middle_dot_is_drawn_at_the_middle_of_its_box() {
    let text = text_in(85, "あ・ああ。");
    let mut picture = Picture::new(100, 40);

    picture.draw_object(&Object::Text(text), 1., &test_font_resources());

    assert!(has_ink(&mut picture, 27..28, 0..30));
    assert!(!has_ink(&mut picture, 25..26, 0..30));
    assert!(!has_ink(&mut picture, 29..30, 0..30));
}

// 詰められるのは、字形の後ろの空きの分までである。テスト用のフォントの「》」の後ろの空きは7.96pxなので、7px詰めれば入る幅73pxの枠では行に残り、10px要る幅70pxの枠では前の字と一緒に次の行へ送られる。
#[test]
fn mark_is_squeezed_only_by_the_blank_after_its_glyph() {
    let (kept, spans) = lines_and_spans(&text_in(73, "あああ》あ"));
    let (pushed, _) = lines_and_spans(&text_in(70, "あああ》あ"));

    assert_eq!(kept, [(0, 4), (4, 5)]);
    assert_spans(
        &spans[..4],
        &[(0., 20.), (20., 40.), (40., 60.), (60., 73.)],
    );
    assert_eq!(pushed, [(0, 2), (2, 5)]);
}

// 開きかっこは、字形の前の空きの分まで詰められる。幅73pxの枠の「ああ《あ」では、「《」が7px詰まって1行に入り、幅70pxの枠では、「《」は次の字と一緒に次の行へ送られる。
#[test]
fn opening_mark_is_squeezed_only_by_the_blank_before_its_glyph() {
    let (kept, spans) = lines_and_spans(&text_in(73, "ああ《あ"));
    let (pushed, _) = lines_and_spans(&text_in(70, "ああ《あ"));

    assert_eq!(kept, [(0, 4)]);
    assert_spans(&spans, &[(0., 20.), (20., 40.), (40., 53.), (53., 73.)]);
    assert_eq!(pushed, [(0, 2), (2, 4)]);
}

// 縦書きでは、約物の空きは字形の上と下で測る。テスト用のフォントの縦の「《」の上の空きは8.36px、「》」の下の空きは7.56pxなので、7px詰めれば入る高さ73pxの枠ではどちらも列に残る。「《」は9px要る高さ71pxの枠で、「》」は8px要る高さ72pxの枠で、次の列へ送られる。
#[test]
fn mark_of_a_column_is_squeezed_only_by_the_blank_above_or_below_its_glyph() {
    let (opened, opening) = lines_and_spans(&column_in(73, "ああ《あ"));
    let (closed, closing) = lines_and_spans(&column_in(73, "あああ》あ"));
    let (opening_pushed, _) = lines_and_spans(&column_in(71, "ああ《あ"));
    let (closing_pushed, _) = lines_and_spans(&column_in(72, "あああ》あ"));

    assert_eq!(opened, [(0, 4)]);
    assert_spans(&opening, &[(0., 20.), (20., 40.), (40., 53.), (53., 73.)]);
    assert_eq!(closed, [(0, 4), (4, 5)]);
    assert_spans(
        &closing[..4],
        &[(0., 20.), (20., 40.), (40., 60.), (60., 73.)],
    );
    assert_eq!(opening_pushed, [(0, 2), (2, 4)]);
    assert_eq!(closing_pushed, [(0, 2), (2, 5)]);
}

// 空きの小さい約物が詰めきったあとの残りは、ほかの約物が引き受ける。幅103pxの枠の「あ》あ、あっ」では17px詰める。「》」は空きの7.96pxをすべて詰め、「、」が残りの9.04pxを詰める。
#[test]
fn mark_with_a_larger_blank_takes_what_a_mark_with_a_smaller_blank_cannot() {
    let (lines, spans) = lines_and_spans(&text_in(103, "あ》あ、あっ"));

    assert_eq!(lines, [(0, 6)]);
    assert_spans(
        &spans,
        &[
            (0., 20.),
            (20., 32.04),
            (32.04, 52.04),
            (52.04, 63.),
            (63., 83.),
            (83., 103.),
        ],
    );
}

// 縦書きの中黒は、上と下の空きのうち小さいほうの2倍まで、ただし字の大きさの半分まで詰まる。高さ70pxの枠の「あ・あっ」では、中黒が10px詰まって、4字が1列に入る。
#[test]
fn middle_dot_of_a_column_is_squeezed_by_up_to_half_of_the_font_size() {
    let (columns, spans) = lines_and_spans(&column_in(70, "あ・あっ"));

    assert_eq!(columns, [(0, 4)]);
    assert_spans(&spans, &[(0., 20.), (20., 30.), (30., 50.), (50., 70.)]);
}

// 詰めて行に残った「。」のあとの空白は、その行の末尾に残り、次の行の頭には来ない。
#[test]
fn space_after_a_squeezed_full_stop_stays_at_the_end_of_its_line() {
    let (lines, _) = lines_and_spans(&text_in(90, "あ、ああ。 あ"));

    assert_eq!(lines, [(0, 6), (6, 7)]);
}

// 横書きでは、詰めても1pxまで足りないだけなら、行に残す。幅63pxの枠の「Aああ。あ」の1行目は、「。」を10px詰めても63.86pxである。右揃えでは、この行も枠の右の端で終わる。
#[test]
fn squeezed_line_may_stick_out_by_up_to_one_pixel_and_ends_at_the_right_edge_when_right_aligned() {
    let (lines, spans) = lines_and_spans(&text_in(63, "Aああ。あ"));
    let (_, at_right) = lines_and_spans(&aligned(text_in(63, "Aああ。あ"), TextAlign::Right));

    assert_eq!(lines, [(0, 4), (4, 5)]);
    assert_spans(
        &spans[..4],
        &[(0., 13.86), (13.86, 33.86), (33.86, 53.86), (53.86, 63.86)],
    );
    assert_spans(
        &at_right[..4],
        &[(-0.86, 13.), (13., 33.), (33., 53.), (53., 63.)],
    );
}

// 縦書きには、この1pxの余裕がない。高さ63pxの枠の「Aああ。あ」では、「。」は前の字と一緒に次の列へ送られる。
#[test]
fn column_has_no_slack_for_a_squeezed_line() {
    let (columns, _) = lines_and_spans(&column_in(63, "Aああ。あ"));

    assert_eq!(columns, [(0, 2), (2, 5)]);
}

// 約物の空きをすべて詰めてちょうど入る列は、詰めて1列に入れる。高さ70pxの枠の「あ、あ」。」では、3つの約物が10pxずつ詰まる。
#[test]
fn column_that_fits_exactly_after_squeezing_every_blank_is_kept() {
    let (columns, spans) = lines_and_spans(&column_in(70, "あ、あ」。"));

    assert_eq!(columns, [(0, 5)]);
    assert_spans(
        &spans,
        &[(0., 20.), (20., 30.), (30., 50.), (50., 60.), (60., 70.)],
    );
}

fn line_ends_of(text: &str, side: i64, is_vertical: bool) -> Vec<(usize, usize)> {
    let object = if is_vertical {
        column_in(side, text)
    } else {
        text_in(side, text)
    };
    lines_and_spans(&object).0
}

// 異体字セレクタや結合文字の付いた「。」も、1つの字として追い込まれる。幅88pxの枠では、「、」の空きだけでは足りず、「。」の空きも詰めて、「。」が行に残る。テスト用のフォントでは、結合文字は7.28pxの幅の字形になるが、それでも詰めれば入る。横書きでも縦書きでも同じである。
#[test]
fn full_stop_with_a_variation_selector_or_a_combining_mark_is_squeezed() {
    for is_vertical in [false, true] {
        for mark in ["", "\u{FE00}", "\u{0301}", "\u{FE00}\u{FE01}"] {
            let text = format!("あ、ああ。{mark}あ");
            let end = text.encode_utf16().count();

            assert_eq!(
                line_ends_of(&text, 88, is_vertical),
                [(0, end - 1), (end - 1, end)],
                "{text:?} vertical: {is_vertical}"
            );
        }
    }
}

// 句読点でもかっこでもない字に付いた結合文字が行からあふれても、行の中の約物の空きは詰めない。
#[test]
fn mark_on_a_plain_character_does_not_squeeze_the_line() {
    for is_vertical in [false, true] {
        let object = if is_vertical {
            column_in(100, "あ、あああ\u{0301}あ")
        } else {
            text_in(100, "あ、あああ\u{0301}あ")
        };
        let (_, spans) = lines_and_spans(&object);

        assert_spans(&spans[1..2], &[(20., 40.)]);
    }
}

// 異体字セレクタの付いた閉じかっこも、1つの字として追い込まれる。
#[test]
fn closing_bracket_with_a_variation_selector_is_squeezed() {
    for is_vertical in [false, true] {
        assert_eq!(
            line_ends_of("ああああ」\u{FE00}あ", 90, is_vertical),
            [(0, 6), (6, 7)],
            "vertical: {is_vertical}"
        );
    }
}

// 異体字セレクタの付いた開きかっこも、行の末尾に残らず、次の字と一緒に次の行へ送られる。
#[test]
fn opening_bracket_with_a_variation_selector_does_not_end_a_line() {
    for is_vertical in [false, true] {
        assert_eq!(
            line_ends_of("あああ「\u{FE00}あ", 85, is_vertical),
            [(0, 3), (3, 6)],
            "vertical: {is_vertical}"
        );
    }
}
