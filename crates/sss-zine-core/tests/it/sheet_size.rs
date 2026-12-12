use sss_zine_core::SheetSize;

// 台紙サイズは、横と縦のpxの文字列から作られる。
#[test]
fn sheet_size_is_parsed_from_width_and_height_text() {
    let size = SheetSize::parse("1200", "1600").unwrap();

    assert_eq!((size.width(), size.height()), (1200, 1600));
}

// 前後の空白は無視される。入力欄に空白が入っても、数として読めるためである。
#[test]
fn spaces_around_the_numbers_are_ignored() {
    let size = SheetSize::parse(" 800 ", "600\t").unwrap();

    assert_eq!((size.width(), size.height()), (800, 600));
}

// 数でない文字列は、台紙サイズにならない。
#[test]
fn text_that_is_not_a_number_is_rejected() {
    for text in ["", " ", "abc", "12px", "1.5", "-100", "+100", "１２００"] {
        assert!(SheetSize::parse(text, "100").is_err(), "width {text:?}");
        assert!(SheetSize::parse("100", text).is_err(), "height {text:?}");
    }
}

// 0pxの辺は、台紙サイズにならない。
#[test]
fn zero_is_rejected() {
    assert!(SheetSize::parse("0", "100").is_err());
    assert!(SheetSize::parse("100", "0").is_err());
}

// 上限のpxまでは台紙サイズになり、上限を超えるとならない。
#[test]
fn the_largest_side_is_accepted_and_one_more_is_rejected() {
    let max = SheetSize::MAX_SIDE;

    assert!(SheetSize::parse(&max.to_string(), &max.to_string()).is_ok());
    assert!(SheetSize::parse(&(max + 1).to_string(), "100").is_err());
    assert!(SheetSize::parse("100", &(max + 1).to_string()).is_err());
}

// 最小の台紙サイズは、1px×1pxである。
#[test]
fn one_pixel_is_the_smallest_side() {
    assert!(SheetSize::parse("1", "1").is_ok());
}
