use sss_zine_core::FontSize;

// フォントサイズは、入力欄の文字列から作られる。1と1000も、フォントサイズになる。
#[test]
fn font_size_is_parsed_from_the_text_of_the_field() {
    for (text, size) in [("24", 24), ("1", 1), ("1000", 1000)] {
        assert_eq!(FontSize::parse(text).unwrap().get(), size, "{text:?}");
    }
}

// 1から1000までの整数でない文字列は、フォントサイズにならない。
#[test]
fn text_that_is_not_a_whole_number_from_1_to_1000_is_rejected() {
    for text in [
        "",
        " ",
        "0",
        "1001",
        "12a",
        "-3",
        "+3",
        "1.5",
        " 12",
        "12 ",
        "4294967296",
    ] {
        assert!(FontSize::parse(text).is_err(), "{text:?}");
    }
}

// 全角の数字は、半角の数字として読まれる。日本語のIMEがオンのまま打った数を、そのまま使えるようにするためである。
#[test]
fn full_width_digits_are_read_as_a_font_size() {
    assert_eq!(FontSize::parse("４８").unwrap().get(), 48);
    assert_eq!(FontSize::parse("1０").unwrap().get(), 10);
}
