use sss_zine_document::{LetterSpacing, LineHeight};

// 文字の間隔は、入力欄の文字列から作られる。-50と200も、文字の間隔になる。全角の数字と全角のマイナスも読む。
#[test]
fn letter_spacing_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [
        ("0", 0),
        ("5", 5),
        ("-5", -5),
        ("-50", -50),
        ("200", 200),
        ("１２", 12),
        ("－１２", -12),
        ("-0", 0),
    ] {
        assert_eq!(
            LetterSpacing::parse(text).unwrap().get(),
            percent,
            "{text:?}"
        );
    }
}

// -50から200までの整数でない文字列は、文字の間隔にならない。
#[test]
fn text_that_is_not_a_whole_number_from_minus_50_to_200_is_not_a_letter_spacing() {
    for text in [
        "",
        " ",
        "-",
        "－",
        "-51",
        "201",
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
        assert!(LetterSpacing::parse(text).is_err(), "{text:?}");
    }
}

// 文字の間隔は、-50から200までの整数から作れる。その外の整数からは作れない。
#[test]
fn letter_spacing_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(LetterSpacing::MIN, -50);
    assert_eq!(LetterSpacing::MAX, 200);
    assert_eq!(LetterSpacing::new(-50).unwrap().get(), -50);
    assert_eq!(LetterSpacing::new(200).unwrap().get(), 200);
    assert!(LetterSpacing::new(-51).is_err());
    assert!(LetterSpacing::new(201).is_err());
    assert_eq!(LetterSpacing::default().get(), 0);
}

// 行の高さは、入力欄の文字列から作られる。50と500も、行の高さになる。全角の数字も読む。空の文字列は「自動」になる。
#[test]
fn line_height_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [
        ("50", Some(50)),
        ("120", Some(120)),
        ("500", Some(500)),
        ("１２０", Some(120)),
        ("", None),
    ] {
        assert_eq!(LineHeight::parse(text).unwrap().get(), percent, "{text:?}");
    }
}

// 50から500までの整数でも、空でもない文字列は、行の高さにならない。
#[test]
fn text_that_is_not_a_whole_number_from_50_to_500_is_not_a_line_height() {
    for text in [
        " ",
        "0",
        "49",
        "501",
        "-50",
        "+50",
        "1.5",
        "12a",
        " 120",
        "120 ",
        "4294967296",
    ] {
        assert!(LineHeight::parse(text).is_err(), "{text:?}");
    }
}

// 行の高さは、50から500までの整数から作れる。その外の整数からは作れない。「自動」は既定である。
#[test]
fn line_height_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(LineHeight::MIN, 50);
    assert_eq!(LineHeight::MAX, 500);
    assert_eq!(LineHeight::new(50).unwrap().get(), Some(50));
    assert_eq!(LineHeight::new(500).unwrap().get(), Some(500));
    assert!(LineHeight::new(49).is_err());
    assert!(LineHeight::new(501).is_err());
    assert_eq!(LineHeight::AUTO.get(), None);
    assert_eq!(LineHeight::default(), LineHeight::AUTO);
}
