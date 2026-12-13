use sss_zine_core::{BackgroundColor, BackgroundColorError};

const NAVY: BackgroundColor = BackgroundColor::new(0, 0, 128);

// 「#」付きの6桁の16進数が、色になる。
#[test]
fn parses_six_digits_with_a_hash() {
    assert_eq!(BackgroundColor::parse("#000080"), Ok(NAVY));
}

// 「#」なしの6桁の16進数が、色になる。
#[test]
fn parses_six_digits_without_a_hash() {
    assert_eq!(BackgroundColor::parse("000080"), Ok(NAVY));
}

// 英字は、大文字でも小文字でも、混ぜても同じ色になる。
#[test]
fn parses_letters_in_any_case() {
    let expected = BackgroundColor::new(0xab, 0xcd, 0xef);

    assert_eq!(BackgroundColor::parse("#abcdef"), Ok(expected));
    assert_eq!(BackgroundColor::parse("#ABCDEF"), Ok(expected));
    assert_eq!(BackgroundColor::parse("aBcDeF"), Ok(expected));
}

// 前後の空白は、無視される。
#[test]
fn ignores_spaces_around_the_code() {
    assert_eq!(BackgroundColor::parse("  #000080\t"), Ok(NAVY));
}

// 色のコードにならない文字列は、エラーになる。
#[test]
fn rejects_text_that_is_not_a_color_code() {
    for text in [
        "",
        "#",
        "#00008",
        "#0000800",
        "00008",
        "0000800",
        "##000080",
        "#00008g",
        "#00 080",
        "＃000080",
        "#００００８０",
        "#+00080",
    ] {
        assert_eq!(
            BackgroundColor::parse(text),
            Err(BackgroundColorError),
            "{text:?}"
        );
    }
}

// 色のコードは、「#」と小文字の6桁になり、読み直すと同じ色になる。
#[test]
fn code_of_a_color_is_lowercase_with_a_hash_and_reads_back() {
    let color = BackgroundColor::new(0xab, 0x0c, 0xef);

    assert_eq!(color.to_hex(), "#ab0cef");
    assert_eq!(BackgroundColor::parse(&color.to_hex()), Ok(color));
}
