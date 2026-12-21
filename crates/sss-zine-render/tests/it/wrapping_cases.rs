use sss_zine_document::TextAlign;
use sss_zine_render::Caret;

use super::support::{assert_spans, formatted, lines_and_spans, test_font_resources, text_in};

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

// 追い込みで詰めた行は、ちょうど枠の幅になる。右揃えでも均等配置でも、その行の字は、左揃えのときと同じ位置に並ぶ。
#[test]
fn squeezed_line_fills_the_width_in_every_alignment() {
    let (_, left) = lines_and_spans(&text_in(85, "あ、ああ。あ"));

    for align in [TextAlign::Right, TextAlign::Justify, TextAlign::Center] {
        let (lines, spans) = lines_and_spans(&formatted(text_in(85, "あ、ああ。あ"), align, 0));

        assert_eq!(lines, [(0, 5), (5, 6)], "{align:?}");
        assert_spans(&spans[..5], &left[..5]);
    }
}

// 行に1字しか入らない枠では、行の頭に置けない字も、1字で1行になる。
#[test]
fn character_kept_off_the_line_start_takes_a_line_alone_when_only_one_fits() {
    let (lines, _) = lines_and_spans(&text_in(30, "ああっ"));

    assert_eq!(lines, [(0, 1), (1, 2), (2, 3)]);
}

// 1字より狭い枠では、1字ずつ行になり、「。」は詰めない。
#[test]
fn full_stop_alone_on_a_line_narrower_than_a_character_is_not_squeezed() {
    let (lines, spans) = lines_and_spans(&text_in(10, "あ。あ"));

    assert_eq!(lines, [(0, 1), (1, 2), (2, 3)]);
    assert_spans(&spans, &[(0., 20.), (0., 20.), (0., 20.)]);
}

// 横書きの行は、枠の幅より1pxまでなら、はみ出しても折り返さない。40pxの「ああ」は、幅39pxの枠では1行で、幅38pxの枠では2行になる。
#[test]
fn line_that_is_one_pixel_wider_than_the_frame_does_not_wrap() {
    let (kept, _) = lines_and_spans(&text_in(39, "ああ"));
    let (wrapped, _) = lines_and_spans(&text_in(38, "ああ"));

    assert_eq!(kept, [(0, 2)]);
    assert_eq!(wrapped, [(0, 1), (1, 2)]);
}

// 右揃えの行は、枠との差が1pxより小さくても、枠の右の端で終わる。幅14pxの枠の「A」は、0.14pxから始まる。
#[test]
fn right_aligned_line_a_little_narrower_than_the_frame_ends_at_the_right_edge() {
    let text = formatted(text_in(14, "A"), TextAlign::Right, 0);

    let (_, spans) = lines_and_spans(&text);

    assert_spans(&spans, &[(0.14, 14.)]);
}

// 空白のあとの「。」も、行の頭に置かない。詰めても入らないときは、前の字を連れて次の行へ送る。
#[test]
fn full_stop_after_a_space_does_not_start_a_line() {
    let (lines, _) = lines_and_spans(&text_in(90, "ああああ 。"));

    assert_eq!(lines, [(0, 3), (3, 6)]);
}

// 空白の前の開くかっこも、行の末尾に置かない。かっこは、空白のあとの字と一緒に次の行へ送る。
#[test]
fn opening_bracket_before_a_space_does_not_end_a_line() {
    let (lines, _) = lines_and_spans(&text_in(70, "ああ「 あ"));

    assert_eq!(lines, [(0, 2), (2, 5)]);
}

// 向きのない引用符は、空白を挟むと禁則の字にならない。空白のあとの引用符の前でも、空白の前の引用符のあとでも、折り返す。
#[test]
fn plain_quote_next_to_a_space_does_not_hold_the_line() {
    let (opening, _) = lines_and_spans(&text_in(60, "ああ \"ああ"));
    let (closing, _) = lines_and_spans(&text_in(60, "ああ\" ああ"));

    assert_eq!(opening, [(0, 3), (3, 6)]);
    assert_eq!(closing, [(0, 4), (4, 6)]);
}

// 単語のあとに付く記号は、空白のあとでは禁則の字にならない。「 -12」のような負の数の前で折り返す。
#[test]
fn minus_sign_after_a_space_starts_a_line() {
    let (lines, _) = lines_and_spans(&text_in(50, "ああ -12"));

    assert_eq!(lines, [(0, 3), (3, 6)]);
}

// 空白の前の開くかっこのせいで行に入らない字は、先に追い込みを試す。かっこの前の空きを詰めて入れば、1行のまま残る。
#[test]
fn character_after_an_opening_bracket_and_a_space_is_squeezed_in_first() {
    let (_, natural) = lines_and_spans(&text_in(200, "ああ「 あ"));
    let width = natural[4].1 as i64 - 2;

    let (lines, _) = lines_and_spans(&text_in(width, "ああ「 あ"));

    assert_eq!(lines, [(0, 5)]);
}

// 離せない字の並びの中に空白があっても、先に追い込みを試す。「。」があふれるとき、「、」「。」「」」の空きを詰めれば、空白のあとの「」」までが1行に入る。
#[test]
fn held_run_with_a_space_inside_is_squeezed_in_first() {
    let (lines, _) = lines_and_spans(&text_in(98, "あ、、あ。 」い"));

    assert_eq!(lines, [(0, 7), (7, 8)]);
}

// 空白を挟んで離せない並びが1行に入りきらないときは、禁則を守らずに、空白のあとで折り返す。「ああ」と20個の空白と「。」は、幅60pxの枠では、「。」の前で折り返す2行になる。
#[test]
fn held_run_across_spaces_longer_than_a_line_breaks_after_the_spaces() {
    let text = format!("ああ{}。", " ".repeat(20));

    let (lines, _) = lines_and_spans(&text_in(60, &text));

    assert_eq!(lines, [(0, 22), (22, 23)]);
}

// 空白を挟んで禁則が効くのは、句読点とかっこだけである。空白のあとの「%」は、行の頭に置いてよい。
#[test]
fn percent_sign_after_a_space_starts_a_line() {
    let (lines, _) = lines_and_spans(&text_in(50, "ああ %"));

    assert_eq!(lines, [(0, 3), (3, 4)]);
}

// 空白が続いても、全角の空白でも、空白のあとの「。」は行の頭に置かない。
#[test]
fn full_stop_after_several_spaces_or_an_ideographic_space_does_not_start_a_line() {
    let (several, _) = lines_and_spans(&text_in(90, "ああああ   。"));
    let (ideographic, _) = lines_and_spans(&text_in(90, "ああああ\u{3000}。"));

    assert_eq!(several, [(0, 3), (3, 8)]);
    assert_eq!(ideographic, [(0, 3), (3, 6)]);
}

// 開くかっこと空白のあとの単語が、かっこと一緒では行に入らないときは、単語の途中で切らずに、空白のあとで折り返す。
#[test]
fn word_after_an_opening_bracket_and_a_space_moves_whole_when_both_do_not_fit() {
    let (lines, _) = lines_and_spans(&text_in(70, "「 Looooo"));

    assert_eq!(lines, [(0, 2), (2, 8)]);
}

// 空白のあとの「〜」は、行の頭に置いてよい。「タイトル 〜サブタイトル〜」は、空白のあとで折り返す。
#[test]
fn wave_dash_after_a_space_starts_a_line() {
    let (lines, _) = lines_and_spans(&text_in(100, "タイトル 〜サブタイトル〜"));

    assert_eq!(lines, [(0, 5), (5, 10), (10, 13)]);
}

// 空白のあとの中黒も、行の頭に置いてよい。「りんご ・みかん」は、空白のあとで折り返す。
#[test]
fn middle_dot_after_a_space_starts_a_line() {
    let (lines, _) = lines_and_spans(&text_in(70, "りんご ・みかん"));

    assert_eq!(lines, [(0, 4), (4, 7), (7, 8)]);
}

// 空白のあとで折り返した行が、入りきらない離せない並びで始まるときは、その行の中で、入るだけの字で折り返す。行は、少なくとも1字を持つ。
#[test]
fn line_that_starts_with_a_held_run_wraps_inside_the_run() {
    let text = format!("ああ{}？？？？", " ".repeat(20));

    let (lines, _) = lines_and_spans(&text_in(60, &text));

    assert_eq!(lines, [(0, 22), (22, 25), (25, 26)]);
}

// 英語の単語のあとに日本語が続くときも、単語の長さは、次の日本語の字の前までで数える。単語が次の行に入るなら、単語を切らずに送る。
#[test]
fn latin_word_followed_by_kana_moves_whole_when_it_fits_the_next_line() {
    let (lines, _) = lines_and_spans(&text_in(60, "あLooooいいい"));

    assert_eq!(lines, [(0, 1), (1, 6), (6, 9)]);
}

// 追い込みで詰める量には、離せない並びのあとの空白を数えない。「。」の空きを詰めれば入る行は、空白があっても1行に残る。
#[test]
fn squeezing_does_not_count_the_spaces_after_the_held_run() {
    let (lines, _) = lines_and_spans(&text_in(94, "ああああ。 い"));

    assert_eq!(lines, [(0, 6), (6, 7)]);
}

// 単語の長さは、空白の前までで数える。「Loooo」だけなら次の行に入るので、空白のあとの単語を足すと入らなくても、単語を切らずに送る。
#[test]
fn word_length_stops_at_the_space_after_it() {
    let (lines, _) = lines_and_spans(&text_in(60, "あLoooo oo"));

    assert_eq!(lines, [(0, 1), (1, 7), (7, 9)]);
}

// 行より長い単語で折り返すときに、それより前の、空白を挟んで離せない所へは戻らない。「あ 。いLooooooooo」の「。」は、行の頭に来ない。
#[test]
fn long_word_does_not_send_the_break_back_before_a_held_mark() {
    let (lines, _) = lines_and_spans(&text_in(100, "あ 。いLooooooooo"));

    assert_eq!(lines.first(), Some(&(0, 7)));
}

// 開くかっこと空白のあとの単語が、1行より長いときは、かっこだけを行に残さない。単語の字が2つ以上入るので、その場で単語を切る。
#[test]
fn opening_bracket_is_not_left_alone_before_a_word_longer_than_a_line() {
    let (lines, _) = lines_and_spans(&text_in(60, "「 Loooooooo"));

    assert_eq!(lines.first(), Some(&(0, 5)));
}

// 空白のあとの離せない字で始まる行に、次の字が入らないときは、その字だけで1行になる。どの行も、少なくとも1字を持ち、行の分け方は終わる。
#[test]
fn line_that_starts_with_a_held_mark_in_a_narrow_frame_holds_one_character() {
    let (lines, _) = lines_and_spans(&text_in(30, "ああ ？？"));

    assert_eq!(lines, [(0, 1), (1, 3), (3, 4), (4, 5)]);
}
