use sss_zine_core::{RgbColor, RgbaColor};

const HALF_NAVY: RgbaColor = RgbaColor::new(RgbColor::new(0, 0, 128), 0x80);

// 「#」付きでも「#」なしでも、8桁の16進数が、赤、緑、青、不透明度の順の色になる。英字の大小と前後の空白は問わない。
#[test]
fn parses_eight_digits_of_red_green_blue_and_opacity() {
    for text in ["#00008080", "00008080", " #00008080\t"] {
        assert_eq!(RgbaColor::parse(text), Ok(HALF_NAVY), "{text}");
    }
    assert_eq!(
        RgbaColor::parse("#AbCdEf12"),
        Ok(RgbaColor::new(RgbColor::new(0xab, 0xcd, 0xef), 0x12))
    );
}

// 8桁の16進数でない文字列は、エラーになる。6桁の色のコードも、エラーになる。
#[test]
fn rejects_text_that_is_not_eight_hex_digits() {
    for text in ["", "#", "#000080", "#0000808", "#000080800", "#0000808g"] {
        assert!(RgbaColor::parse(text).is_err(), "{text}");
    }
}

// 色のコードは、「#」と、小文字の8桁の16進数である。
#[test]
fn hex_is_a_hash_and_eight_lowercase_digits() {
    assert_eq!(HALF_NAVY.to_hex(), "#00008080");
    assert_eq!(HALF_NAVY.rgb(), RgbColor::new(0, 0, 128));
    assert_eq!(HALF_NAVY.alpha(), 0x80);
}
