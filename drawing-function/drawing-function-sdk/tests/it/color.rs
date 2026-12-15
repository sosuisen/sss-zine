use drawing_function_sdk::Color;

// 8桁の16進数が、赤、緑、青、不透明度に分かれる。
#[test]
fn splits_eight_hex_digits_into_red_green_blue_and_opacity() {
    let color = Color::parse("0a1B2cff").unwrap();

    assert_eq!(
        (color.red, color.green, color.blue, color.opacity),
        (0x0a, 0x1b, 0x2c, 0xff)
    );
}

// 色は、小文字の8桁の16進数に戻せる。
#[test]
fn gives_the_color_back_as_eight_lowercase_hex_digits() {
    assert_eq!(Color::parse("0A1B2CFF").unwrap().hex(), "0a1b2cff");
}

// 8桁でない文字列は、色にならない。
#[test]
fn takes_no_color_from_a_text_that_is_not_eight_characters_long() {
    assert_eq!(Color::parse("ffcc00"), None);
    assert_eq!(Color::parse("ffcc00ff0"), None);
}

// 16進数でない文字を含む文字列は、色にならない。符号や、全角の文字も含む。
#[test]
fn takes_no_color_from_a_text_with_a_character_that_is_not_a_hex_digit() {
    assert_eq!(Color::parse("ffcc00fg"), None);
    assert_eq!(Color::parse("+fcc00ff"), None);
    assert_eq!(Color::parse("あcc00f"), None);
}
