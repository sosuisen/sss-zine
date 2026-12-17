use drawing_function_sdk::Color;

// 6桁の16進数が、赤、緑、青に分かれる。
#[test]
fn splits_six_hex_digits_into_red_green_and_blue() {
    let color = Color::parse("0a1B2c").unwrap();

    assert_eq!((color.red, color.green, color.blue), (0x0a, 0x1b, 0x2c));
}

// 色は、小文字の6桁の16進数に戻せる。
#[test]
fn gives_the_color_back_as_six_lowercase_hex_digits() {
    assert_eq!(Color::parse("0A1B2C").unwrap().hex(), "0a1b2c");
}

// 6桁でない文字列は、色にならない。不透明度を足した8桁も、色にならない。
#[test]
fn takes_no_color_from_a_text_that_is_not_six_characters_long() {
    assert_eq!(Color::parse("ffcc0"), None);
    assert_eq!(Color::parse("ffcc000"), None);
    assert_eq!(Color::parse("ffcc00ff"), None);
}

// 16進数でない文字を含む文字列は、色にならない。符号や、全角の文字も含む。
#[test]
fn takes_no_color_from_a_text_with_a_character_that_is_not_a_hex_digit() {
    assert_eq!(Color::parse("ffcc0g"), None);
    assert_eq!(Color::parse("+fcc00"), None);
    assert_eq!(Color::parse("あcc0"), None);
}
