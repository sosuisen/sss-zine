use sss_zine_document::{Object, WritingMode};

use super::support::{
    Picture, assert_spans, column_in, lines_and_spans, test_font_resources, text_in,
};
use super::vertical::{assert_same_size, ink_sizes};

const EM: f32 = 20.;

fn length_in_a_column(character: &str) -> f32 {
    let (_, spans) = lines_and_spans(&column_in(200, character));
    assert_eq!(spans.len(), 1, "{character:?} {spans:?}");
    spans[0].1 - spans[0].0
}

fn width_in_a_row(character: &str) -> f32 {
    let (_, spans) = lines_and_spans(&text_in(200, character));
    spans[0].1 - spans[0].0
}

fn assert_stands(character: &str) {
    let length = length_in_a_column(character);
    assert!((length - EM).abs() < 0.01, "{character:?} {length}");
}

fn assert_lies(character: &str) {
    let (length, width) = (length_in_a_column(character), width_in_a_row(character));
    assert!((width - EM).abs() > 1., "{character:?} {width}");
    assert!((length - width).abs() < 0.01, "{character:?} {length}");
}

fn assert_drawn_upright(character: &str) {
    let flat = ink_sizes(WritingMode::HorizontalTb, character)[0];
    let column = ink_sizes(WritingMode::VerticalRl, character)[0];
    assert!((flat.0 - flat.1).abs() >= 4, "{character:?} {flat:?}");
    assert_same_size(column, flat);
}

fn assert_drawn_sideways(character: &str) {
    let flat = ink_sizes(WritingMode::HorizontalTb, character)[0];
    let column = ink_sizes(WritingMode::VerticalRl, character)[0];
    assert!((flat.0 - flat.1).abs() >= 4, "{character:?} {flat:?}");
    assert_same_size(column, (flat.1, flat.0));
}

// 縦書きで、「§」「±」「×」「÷」は立ち、1字がフォントサイズ1つ分の高さを取る。
#[test]
fn section_sign_and_math_signs_stand_upright_in_a_column() {
    for character in ["§", "±", "×", "÷"] {
        assert_stands(character);
    }
    assert_drawn_upright("§");
}

// 縦書きで、「–」（U+2013）と「→」「←」「↑」「↓」は寝て、字の送り幅の分だけ高さを取る。
#[test]
fn en_dash_and_arrows_lie_sideways_in_a_column() {
    for character in ["–", "→", "←", "↑", "↓"] {
        assert_lies(character);
    }
    assert_drawn_sideways("–");
}

const STANDING: &str = "©®¼†№™℃Ⅳ①∞■★♪々〒あ漢ａ１％한😀";
const LYING: &str = "Aé°¥1αωБяאبกế•″€⇒≠√─ｱﾞ｢";

// 縦書きで、UAX #50の表の値がUの字は立ち、Rの字は寝る。「°」、ギリシャ文字、キリル文字、ベトナム語の「ế」、半角のカタカナは、Rである。
#[test]
fn characters_stand_or_lie_by_the_table_of_uax_50() {
    for character in STANDING.chars() {
        assert_stands(&character.to_string());
    }
    for character in LYING.chars() {
        assert_lies(&character.to_string());
    }
}

// 縦書きで、値がTuの字は、立ったまま、フォントの縦書き用の字形で描かれる。「、」は、横書きでは字の箱の左下に、縦書きでは右上にある。縦書き用の字形のない「！」は、横書きと同じ形で立つ。
#[test]
fn ideographic_comma_stands_with_its_vertical_form() {
    for character in ["、", "。", "っ", "ァ", "！", "？"] {
        assert_stands(character);
    }
    let resources = test_font_resources();
    let mut picture = Picture::new(200, 200);
    picture.draw_object(&Object::Text(column_in(200, "、")), 1., &resources);
    let ink = picture.dark_ink().unwrap();
    let center = resources
        .text_layout(&column_in(200, "、"), 1.)
        .geometry()
        .line_edges(0)
        .1;
    assert!(ink.left as f32 >= center, "{ink:?} {center}");
    assert!(ink.bottom as f32 <= EM / 2., "{ink:?}");
    assert_drawn_upright("！");
}

// 縦書きで、値がTrの字は、フォントに縦書き用の字形があれば、その字形で立つ。「ー」は縦の線になり、かっこ、「：」、「“」は、フォントサイズ1つ分の高さを取る。
#[test]
fn bracket_and_long_vowel_mark_stand_with_their_vertical_forms() {
    for character in ["「", "）", "ー", "〜", "：", "“"] {
        assert_stands(character);
    }
    assert_drawn_sideways("ー");
}

// 縦書きで、英字と数字と「–」と「°」は、寝たまま、横書きと同じ間隔で続けて並ぶ。
#[test]
fn letters_digits_and_marks_that_lie_run_on_as_in_a_row() {
    let text = "A–B25°C";
    let (_, column) = lines_and_spans(&column_in(200, text));
    let (_, row) = lines_and_spans(&text_in(200, text));

    assert_spans(&column, &row);
}

fn assert_stands_with_its_mark(base: &str, mark: &str) {
    let grapheme = format!("{base}{mark}");
    let mark_width = width_in_a_row(&grapheme) - width_in_a_row(base);
    let length = length_in_a_column(&grapheme);
    assert!(
        (length - EM - mark_width).abs() < 0.01,
        "{grapheme:?} {length} {mark_width}"
    );
}

// 縦書きで、1つの字として数える並び（書記素）は、最初の字の値に従う。「あ」と「§」は、結合文字が付いてもフォントサイズ1つ分の高さを取り、幅のある結合文字は、その幅の分だけ足す。「A」に付いた濁点の結合文字は、値がUでも、一緒に寝る。
#[test]
fn grapheme_stands_or_lies_by_its_first_character() {
    assert_stands_with_its_mark("あ", "\u{301}");
    assert_stands_with_its_mark("§", "\u{301}");
    assert_lies("A\u{3099}");
}

// 縦書きで、立てる字に付いた半角の濁点と半濁点（U+FF9E、U+FF9F）は、立って、フォントサイズ1つ分の高さを取る。次の字は、そのすぐ下に来る。
#[test]
fn halfwidth_voicing_mark_on_a_kana_stands_one_em_high() {
    for text in ["あ\u{FF9E}い", "あ\u{FF9F}い"] {
        let (_, spans) = lines_and_spans(&column_in(200, text));
        assert_spans(&spans, &[(0., 40.), (40., 60.)]);
    }
}

// 縦書きで、フォントに字形のない結合文字が、立てる字に付いて幅を持つときは、寝て、その幅の分だけ高さを取る。次の字は、そのすぐ下に来る。
#[test]
fn combining_mark_without_a_glyph_takes_its_width_below_a_kana() {
    let (_, spans) = lines_and_spans(&column_in(200, "あ\u{301}い"));

    assert_spans(&spans, &[(0., 27.28), (27.28, 47.28)]);
}

fn assert_stands_in_whole_ems(grapheme: &str) {
    let length = length_in_a_column(grapheme);
    let ems = length / EM;
    assert!((ems - ems.round()).abs() < 0.001, "{grapheme:?} {length}");
}

// 縦書きで、絵文字として見せる書記素は、表の値がRでも、立つ。絵文字で見せる字（「➕」「➖」「➗」「➰」「😀」）、U+FE0Fの付いた字（「➡️」）、肌の色の付いた字（「☝🏽」）、ゼロ幅接合子でつないだ絵文字、キーの形の絵文字、国旗が、これに当たる。
#[test]
fn grapheme_shown_as_an_emoji_stands_upright() {
    for grapheme in [
        "➕",
        "➖",
        "➗",
        "➰",
        "😀",
        "➡\u{FE0F}",
        "↔\u{FE0F}",
        "☝🏽",
        "↔\u{200D}↕",
        "1\u{FE0F}\u{20E3}",
        "🇯🇵",
    ] {
        assert_stands_in_whole_ems(grapheme);
    }
}

// 縦書きで、文字として見せる記号は、表の値に従う。「→」、U+FE0Fの付かない「➡」、U+FE0Eの付いた「➡」と「➕」は、寝る。絵文字にならない字は、U+FE0Fが付いても寝る。
#[test]
fn symbol_shown_as_text_follows_the_table() {
    for grapheme in [
        "→",
        "➡",
        "➡\u{FE0E}",
        "➕\u{FE0E}",
        "A\u{FE0F}",
        "A\u{200D}",
    ] {
        assert_lies(grapheme);
    }
}

// 縦書きで、囲みの結合文字（U+20DD、U+20E3）を含む書記素は、最初の字の値がRでも、立つ。キーの形の絵文字「1️⃣」が、これに当たる。テスト用のフォントには囲みの字形がないので、最初の字と囲みが、フォントサイズ1つ分ずつの高さを取る。
#[test]
fn grapheme_with_an_enclosing_mark_stands_upright() {
    for grapheme in ["A\u{20DD}", "1\u{FE0F}\u{20E3}"] {
        let length = length_in_a_column(grapheme);
        assert!((length - EM * 2.).abs() < 0.01, "{grapheme:?} {length}");
    }
}

// 縦書きで、値がTrの字は、フォントに縦書き用の字形がなければ、寝かせて描かれる。テスト用のフォントでは、「；」「゠」「〰」が、これに当たる。結合文字が付いても、一緒に寝る。
#[test]
fn mark_without_a_vertical_form_in_the_font_lies_sideways() {
    for character in ["；", "゠", "〰"] {
        assert_drawn_sideways(character);
    }
    let marked = "゠\u{301}";
    assert!((length_in_a_column(marked) - width_in_a_row(marked)).abs() < 0.01);
}

fn lengths_in_a_column(height: i64, text: &str) -> Vec<f32> {
    let (_, spans) = lines_and_spans(&column_in(height, text));
    spans.iter().map(|span| span.1 - span.0).collect()
}

fn length_of_the_sign(text: &str) -> f32 {
    let index = text
        .chars()
        .position(|character| "±×÷".contains(character))
        .unwrap();
    lengths_in_a_column(200, text)[index]
}

fn assert_second_stands(text: &str) {
    let length = lengths_in_a_column(200, text)[1];
    assert!((length - EM).abs() < 0.01, "{text:?} {length}");
}

// 縦書きで、数字か英字にじかにはさまれた「±」「×」「÷」「∞」は、値がUでも寝て、横書きと同じ間隔で続けて並ぶ。続けて並ぶ式でも、ギリシャ文字とキリル文字でも、同じである。
#[test]
fn math_sign_between_letters_or_digits_lies_sideways_with_them() {
    for text in ["3×4÷2±1", "a×b÷c", "α×Я", "a∞b"] {
        let (_, column) = lines_and_spans(&column_in(200, text));
        let (_, row) = lines_and_spans(&text_in(200, text));
        assert_spans(&column, &row);
    }
    let flat = ink_sizes(WritingMode::HorizontalTb, "4±2")[1];
    let column = ink_sizes(WritingMode::VerticalRl, "4±2")[1];
    assert!((flat.0 - flat.1).abs() >= 2, "{flat:?}");
    assert_same_size(column, (flat.1, flat.0));
}

// 縦書きで、「±」「×」「÷」「∞」は、前か後ろが、寝る数字か英字か半角の丸かっこでなければ、立つ。日本語の字、全角の数字、空白、半角の丸かっこのほかの記号のとなりと、段落の頭と終わりが、これに当たる。
#[test]
fn math_sign_stands_unless_a_letter_a_digit_or_a_parenthesis_is_on_both_sides() {
    for text in [
        "差±1",
        "○×ク",
        "３×４",
        " × ",
        "3× 4",
        " ×4",
        "a×−b",
        "%×b",
        "[a]×b",
        "（a）×b",
        "b×（",
        "3×",
        "3×\n4",
        "±1",
    ] {
        let length = length_of_the_sign(text);
        assert!((length - EM).abs() < 0.01, "{text:?} {length}");
    }
}

// 縦書きで、半角の丸かっこにじかにはさまれた「×」「÷」も寝て、横書きと同じ送り幅の分だけ高さを取る。
#[test]
fn math_sign_beside_a_half_width_parenthesis_lies_sideways() {
    for (text, sign) in [("(a+b)×c", "×"), ("2×(3+4)", "×"), ("(a)÷(b)", "÷")] {
        let length = length_of_the_sign(text);
        assert!(
            (length - width_in_a_row(sign)).abs() < 0.01,
            "{text:?} {length}"
        );
    }
}

// 縦書きで、英数字にはさまれて寝る記号は、「±」「×」「÷」「∞」の4つだけである。値がUのほかの字は、数学の記号の「♯」と全角の「＋」も、英字にはさまれても立つ。
#[test]
fn other_upright_character_stands_between_letters() {
    for text in ["I❤NY", "A漢B", "A§B", "C♯m", "1＋1", "a◽b", "1➕1"] {
        assert_second_stands(text);
    }
}

// 縦書きの数学の記号の向きは、文字の並びだけで決まる。枠が低くなって、記号の前と後ろで列が分かれても、変わらない。
#[test]
fn column_break_beside_a_math_sign_does_not_turn_it() {
    let text = "3×4";
    let (columns, _) = lines_and_spans(&column_in(15, text));

    assert_eq!(columns, [(0, 1), (1, 2), (2, 3)]);
    let (short, long) = (
        lengths_in_a_column(15, text)[1],
        lengths_in_a_column(200, text)[1],
    );
    assert!((short - long).abs() < 0.01, "{short} {long}");
    assert!((short - width_in_a_row("×")).abs() < 0.01, "{short}");
}

// 縦書きで、立てる字のとなりの「–」は、フォントに縦書き用の字形があっても、横書きの字形を寝かせて描かれる。立てる字が前にあっても、あとにあっても、同じである。
#[test]
fn dash_beside_an_upright_character_is_drawn_with_its_form_of_a_row() {
    let flat = ink_sizes(WritingMode::HorizontalTb, "–")[0];
    for (text, index) in [("あ–", 1), ("–あ", 0)] {
        let column = ink_sizes(WritingMode::VerticalRl, text)[index];
        assert_same_size(column, (flat.1, flat.0));
    }
}

// 縦書きで、列の末尾の半角の空白は、横書きの空白の幅の分だけ高さを取る。
#[test]
fn trailing_space_of_a_column_is_as_long_as_it_is_wide_in_a_row() {
    let length = lengths_in_a_column(200, "あ ")[1];
    let width = width_in_a_row(" ");

    assert!(width < EM - 1., "{width}");
    assert!((length - width).abs() < 0.01, "{length} {width}");
}
