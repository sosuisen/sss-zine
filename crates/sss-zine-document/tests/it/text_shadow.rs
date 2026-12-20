use sss_zine_document::{ShadowBlur, ShadowOffset};

// 影のずれは、入力欄の文字列から作られる。-100と100も、ずれになる。全角の数字と全角のマイナスも読む。
#[test]
fn shadow_offset_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [
        ("0", 0),
        ("5", 5),
        ("-5", -5),
        ("-100", -100),
        ("100", 100),
        ("２０", 20),
        ("－２０", -20),
        ("-0", 0),
    ] {
        assert_eq!(
            ShadowOffset::parse(text).unwrap().get(),
            percent,
            "{text:?}"
        );
    }
}

// -100から100までの整数でない文字列は、影のずれにならない。
#[test]
fn text_that_is_not_a_whole_number_from_minus_100_to_100_is_not_a_shadow_offset() {
    for text in [
        "",
        " ",
        "-",
        "－",
        "-101",
        "101",
        "--5",
        "+5",
        "5-",
        "1.5",
        "12a",
        " 12",
        "12 ",
        "99999999999999999999",
        "-99999999999999999999",
    ] {
        assert!(ShadowOffset::parse(text).is_err(), "{text:?}");
    }
}

// 影のずれは、-100から100までの整数から作れる。その外の整数からは作れない。既定は5である。
#[test]
fn shadow_offset_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(ShadowOffset::MIN, -100);
    assert_eq!(ShadowOffset::MAX, 100);
    assert_eq!(ShadowOffset::new(-100).unwrap().get(), -100);
    assert_eq!(ShadowOffset::new(100).unwrap().get(), 100);
    assert!(ShadowOffset::new(-101).is_err());
    assert!(ShadowOffset::new(101).is_err());
    assert_eq!(ShadowOffset::default().get(), 5);
}

// 影のぼかしは、入力欄の文字列から作られる。0と100も、ぼかしになる。全角の数字も読む。
#[test]
fn shadow_blur_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [("0", 0), ("5", 5), ("100", 100), ("４０", 40)] {
        assert_eq!(ShadowBlur::parse(text).unwrap().get(), percent, "{text:?}");
    }
}

// 0から100までの整数でない文字列は、影のぼかしにならない。
#[test]
fn text_that_is_not_a_whole_number_from_0_to_100_is_not_a_shadow_blur() {
    for text in [
        "",
        " ",
        "-",
        "-1",
        "-0",
        "101",
        "+5",
        "1.5",
        "12a",
        " 12",
        "12 ",
        "4294967296",
    ] {
        assert!(ShadowBlur::parse(text).is_err(), "{text:?}");
    }
}

// 影のぼかしは、0から100までの整数から作れる。その外の整数からは作れない。既定は5である。
#[test]
fn shadow_blur_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(ShadowBlur::MIN, 0);
    assert_eq!(ShadowBlur::MAX, 100);
    assert_eq!(ShadowBlur::new(0).unwrap().get(), 0);
    assert_eq!(ShadowBlur::new(100).unwrap().get(), 100);
    assert!(ShadowBlur::new(101).is_err());
    assert_eq!(ShadowBlur::default().get(), 5);
}
