use sss_zine_document::{
    Frame, LetterSpacing, LineHeight, TextAlign, TextFormat, TextObject, WritingMode,
};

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
    layout.geometry().cell_boxes((0, end))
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
    let geometry = layout.geometry();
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

// 右揃えの行は、行の末尾の空白を数えずに、右に寄る。字は、枠の右の端で終わり、空白は、その外に出る。折り返すかどうかを決める幅は枠より1px広いが、揃えには使わない。
#[test]
fn right_aligned_line_ends_at_its_last_character_and_not_at_its_last_space() {
    let text = with_format(text_in(100, "あい "), |format| {
        format.align = TextAlign::Right;
    });

    let boxes = boxes_of(&text);

    assert_boxes(
        &boxes,
        &[
            (60., 0., 80., 30.),
            (80., 0., 100., 30.),
            (100., 0., 105.8, 30.),
        ],
    );
}

// ハイフンでつないだ単語は、ハイフンのあとで折り返す。
#[test]
fn word_with_a_hyphen_wraps_after_the_hyphen() {
    let lines = lines_of(&text_in(45, "aa-bb cc"));

    assert_eq!(lines, [(0, 3), (3, 6), (6, 8)]);
}

// 両端揃えでは、折り返した行の単語の間の空白が、フォントサイズの半分まで広がり、残りは字の間に入って、行の最後の字が、枠の右の端で終わる。段落の最後の行は、広がらない。幅110pxの枠の「ああ いい うう」では、空白の箱が10px広がり、かなの間が7.1pxずつ空く。
#[test]
fn justified_line_widens_its_spaces_first_but_the_last_line_does_not() {
    let text = with_format(text_in(110, "ああ いい うう"), |format| {
        format.align = TextAlign::Justify;
    });

    let boxes = boxes_of(&text);

    assert_boxes(
        &boxes,
        &[
            (0., 0., 20., 30.),
            (27.1, 0., 47.1, 30.),
            (47.1, 0., 62.9, 30.),
            (62.9, 0., 82.9, 30.),
            (90., 0., 110., 30.),
            (110., 0., 115.8, 30.),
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

// 1行より長い単語は、前の行に1字しか入らないときは、次の行に送られたあと、単語の中で、行に入るだけの字ごとに折り返す。
#[test]
fn word_longer_than_a_line_wraps_inside_the_word() {
    let lines = lines_of(&text_in(49, "ab abcdefghij kl"));

    assert_eq!(lines, [(0, 3), (3, 7), (7, 12), (12, 16)]);
}

// 改行の文字で行が変わる。空の行も、最後の改行のあとの行も、1行として数えられ、1行分の高さを持つ。
#[test]
fn line_break_characters_start_new_lines_and_empty_lines_are_as_high_as_a_line() {
    let text = text_in(100, "あ\n\nい\n");

    let lines = lines_of(&text);
    let height = test_font_resources().text_layout(&text, 1.).height();

    assert_eq!(lines, [(0, 1), (2, 2), (3, 4), (5, 5)]);
    assert_eq!(height, 120.);
}

// 行の高さを200%にすると、20pxの字の行は40pxずつ、80%にすると16pxずつ進む。
#[test]
fn line_height_sets_the_distance_between_the_lines() {
    let boxes_at = |percent| {
        boxes_of(&with_format(text_in(100, "あ\nあ"), |format| {
            format.line_height = LineHeight::new(percent).unwrap();
        }))
    };

    assert_boxes(&boxes_at(200), &[(0., 0., 20., 40.), (0., 40., 20., 80.)]);
    assert_boxes(&boxes_at(80), &[(0., 0., 20., 16.), (0., 16., 20., 32.)]);
}

// 中央揃えの行は、枠の幅の中央に寄る。
#[test]
fn centered_line_sits_in_the_middle_of_the_frame() {
    let text = with_format(text_in(100, "あい"), |format| {
        format.align = TextAlign::Center;
    });

    let boxes = boxes_of(&text);

    assert_boxes(&boxes, &[(30., 0., 50., 30.), (50., 0., 70., 30.)]);
}

// 倍率を2にすると、字の幅は2倍になる。行の高さは、倍率をかけたあとで整数に丸めるので、59pxになる。
#[test]
fn layout_at_a_scale_rounds_the_line_height_after_scaling() {
    let resources = test_font_resources();

    let layout = resources.text_layout(&text_in(100, "あい"), 2.);
    let boxes = layout.geometry().cell_boxes((0, 2));

    assert_boxes(&boxes, &[(0., 0., 40., 59.), (40., 0., 80., 59.)]);
}

// 空白を含む日本語と英語の混ざった行では、日本語の字の間でも、英語の単語の前でも折り返す。
#[test]
fn mixed_text_wraps_between_japanese_characters_and_before_english_words() {
    let lines = lines_of(&text_in(60, "あいabc うえお"));

    assert_eq!(lines, [(0, 2), (2, 7), (7, 9)]);
}

// 行は、上の端、ベースライン、下の端を持つ。20pxの字の1行目では、0px、22px、30pxである。2行目では、30pxずつ下がる。
#[test]
fn line_has_a_top_a_baseline_and_a_bottom() {
    let resources = test_font_resources();

    let layout = resources.text_layout(&text_in(100, "あ\nい"), 1.);
    let geometry = layout.geometry();

    assert_eq!(geometry.line_edges(0), (0., 22., 30.));
    assert_eq!(geometry.line_edges(1), (30., 52., 60.));
}

// 1行より長い単語は、前の行に2字以上入るときは、次の行に送られず、その行の残りを埋めてから、単語の中で折り返す。
#[test]
fn word_longer_than_a_line_fills_the_rest_of_the_line_before_it_wraps() {
    let lines = lines_of(&text_in(60, "ab abcdefghij"));

    assert_eq!(lines[0], (0, 5));
}

// 両端揃えでは、折り返した行の漢字とかなの間も、かなとかなの間も、同じだけ広がる。
#[test]
fn justified_line_widens_between_kanji_and_kana_alike() {
    let text = with_format(text_in(110, "山ああ川あ山"), |format| {
        format.align = TextAlign::Justify;
    });

    let boxes = boxes_of(&text);

    assert_boxes(
        &boxes,
        &[
            (0., 0., 20., 30.),
            (22.5, 0., 42.5, 30.),
            (45., 0., 65., 30.),
            (67.5, 0., 87.5, 30.),
            (90., 0., 110., 30.),
            (0., 30., 20., 60.),
        ],
    );
}

fn spaced(align: TextAlign, text: &str) -> TextObject {
    with_format(text_in(100, text), |format| {
        format.align = align;
        format.letter_spacing = LetterSpacing::new(10).unwrap();
    })
}

// 字間は、どの揃えでも、字の左と右に半分ずつ付く。字間が2pxの中央揃えの行は、左右に同じだけ空きができる。
#[test]
fn centered_line_with_letter_spacing_has_the_same_room_on_both_sides() {
    let boxes = boxes_of(&spaced(TextAlign::Center, "あい"));

    assert_boxes(&boxes, &[(29., 0., 49., 30.), (51., 0., 71., 30.)]);
}

// 字間が2pxの右揃えの行は、最後の字のあとに字間の半分の1pxを空けて、枠の右の端で終わる。
#[test]
fn right_aligned_line_with_letter_spacing_keeps_half_of_it_after_its_last_character() {
    let boxes = boxes_of(&spaced(TextAlign::Right, "あい"));

    assert_boxes(&boxes, &[(57., 0., 77., 30.), (79., 0., 99., 30.)]);
}

// URLのような、「/」でつないだ単語は、「/」のあとで折り返す。
#[test]
fn word_with_a_slash_wraps_after_the_slash() {
    let lines = lines_of(&text_in(45, "aa/bb cc"));

    assert_eq!(lines, [(0, 3), (3, 6), (6, 8)]);
}

// 句読点は、行の頭に来ない。行の頭に来るはずの「。」は、前の字と一緒に次の行へ送られる。
#[test]
fn full_stop_does_not_start_a_line_and_takes_the_character_before_it_along() {
    let lines = lines_of(&text_in(60, "あいう。えお"));

    assert_eq!(lines, [(0, 2), (2, 5), (5, 6)]);
}

// 開きかっこは、行の末尾に残らない。行の末尾に来るはずの「「」は、次の行へ送られる。
#[test]
fn opening_bracket_does_not_end_a_line() {
    let lines = lines_of(&text_in(60, "あい「うえ"));

    assert_eq!(lines, [(0, 2), (2, 5)]);
}

// 行の頭に来られない字が続くときは、まとめて前の字と一緒に次の行へ送られる。
#[test]
fn run_of_marks_that_do_not_start_a_line_stays_together() {
    let lines = lines_of(&text_in(60, "あいう」。え"));

    assert_eq!(lines, [(0, 2), (2, 5), (5, 6)]);
}

// 小さい「っ」と長音の「ー」は、行の頭に来ない。
#[test]
fn small_kana_and_the_long_vowel_mark_do_not_start_a_line() {
    assert_eq!(lines_of(&text_in(60, "あいうっえ")), [(0, 2), (2, 5)]);
    assert_eq!(lines_of(&text_in(60, "あいうーえ")), [(0, 2), (2, 5)]);
}

// 1字しか入らない狭い枠では、句読点も行の頭に来る。行は空にならず、字は消えない。
#[test]
fn mark_starts_a_line_when_the_frame_holds_only_one_character() {
    let lines = lines_of(&text_in(20, "あ。い"));

    assert_eq!(lines, [(0, 1), (1, 2), (2, 3)]);
}
