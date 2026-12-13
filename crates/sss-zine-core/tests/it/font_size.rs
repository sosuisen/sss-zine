use sss_zine_core::FontSize;

// フォントサイズは、入力欄の文字列から作られる。1と1000も、フォントサイズになる。
#[test]
fn font_size_is_parsed_from_the_text_of_the_field() {
    for (text, size) in [("24", 24), ("1", 1), ("1000", 1000)] {
        assert_eq!(FontSize::parse(text).unwrap().get(), size, "{text:?}");
    }
}
