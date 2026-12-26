use sss_zine_document::{SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset, SheetSizePresetKind};

// 台紙サイズは、横と縦のpxの文字列から作られる。
#[test]
fn sheet_size_is_parsed_from_width_and_height_text() {
    let size = SheetSize::parse("1200", "1600").unwrap();

    assert_eq!((size.width(), size.height()), (1200, 1600));
}

// 全角の数字は、半角の数字として読まれる。日本語のIMEがオンのまま打った数を、そのまま使えるようにするためである。
#[test]
fn full_width_digits_are_read_as_half_width_digits() {
    let size = SheetSize::parse("１２００", "1６00").unwrap();

    assert_eq!((size.width(), size.height()), (1200, 1600));
}

// 数でない文字列は、台紙サイズにならない。
#[test]
fn text_that_is_not_a_number_is_rejected() {
    for text in [
        "", " ", " 100", "abc", "12px", "1.5", "-100", "+100", "一二",
    ] {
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

// 規定値は、A4(144dpi)、はがき(288dpi)、3:4、1:1の4つで、この順に並ぶ。コアは名前を持たず、種類を持つ。
#[test]
fn presets_are_a4_then_postcard_then_three_to_four_then_square() {
    let presets: Vec<_> = SHEET_SIZE_PRESETS
        .iter()
        .map(|preset| (preset.kind(), preset.size().width(), preset.size().height()))
        .collect();

    assert_eq!(
        presets,
        [
            (SheetSizePresetKind::A4, 1192, 1684),
            (SheetSizePresetKind::Postcard, 1134, 1678),
            (SheetSizePresetKind::ThreeToFour, 1200, 1600),
            (SheetSizePresetKind::Square, 1000, 1000),
        ]
    );
}

// 既定の台紙サイズは、最初の規定値である。
#[test]
fn default_size_is_the_first_preset() {
    assert_eq!(SheetSize::default(), SHEET_SIZE_PRESETS[0].size());
}

// 規定値と同じサイズからは、その規定値が見つかる。
#[test]
fn preset_is_found_from_its_size() {
    for preset in &SHEET_SIZE_PRESETS {
        assert_eq!(SheetSizePreset::matching(preset.size()), Some(preset));
    }
}

// どの規定値とも違うサイズからは、規定値は見つからない。横だけ、または縦だけが同じでも、見つからない。
#[test]
fn no_preset_is_found_from_a_size_that_differs_from_every_preset() {
    for (width, height) in [("640", "480"), ("1192", "1600"), ("1000", "1684")] {
        let size = SheetSize::parse(width, height).unwrap();

        assert_eq!(SheetSizePreset::matching(size), None, "{width}x{height}");
    }
}

// 入力欄に入れてよい文字列は、半角と全角の数字だけでできた文字列である。全角の数字は、半角に直される。
#[test]
fn side_input_keeps_digits_and_turns_full_width_digits_into_half_width() {
    assert_eq!(SheetSize::side_input("1200").as_deref(), Some("1200"));
    assert_eq!(SheetSize::side_input("１２00").as_deref(), Some("1200"));
    assert_eq!(SheetSize::side_input("０９").as_deref(), Some("09"));
}

// 空の文字列は、入力欄に入れてよい。描き手が、欄を空にしてから打ち直せるようにするためである。
#[test]
fn side_input_accepts_empty_text() {
    assert_eq!(SheetSize::side_input("").as_deref(), Some(""));
}

// 数字でない文字を含む文字列は、入力欄に入れてはいけない。
#[test]
fn side_input_rejects_text_with_a_character_that_is_not_a_digit() {
    for text in ["abc", "12a", " 12", "1.5", "-1", "+1", "あ", "一", "12 "] {
        assert_eq!(SheetSize::side_input(text), None, "{text:?}");
    }
}

// 台紙に合わせた画像の大きさは、縦横の比を保ち、台紙に収まる最大の大きさである。大きい画像は小さくなり、小さい画像は大きくなる。
#[test]
fn fitted_size_is_the_largest_size_of_the_same_ratio_inside_the_sheet() {
    let sheet = SheetSize::new(1000, 800).unwrap();

    assert_eq!(sheet.fitted(2000, 1000), (1000, 500));
    assert_eq!(sheet.fitted(1500, 2000), (600, 800));
    assert_eq!(sheet.fitted(10, 8), (1000, 800));
}

// 台紙に合わせた画像の大きさは、四捨五入で整数にし、ちょうど半分は切り上げる。333.67pxは334pxに、400.5pxは401pxに、500.4998pxは500pxになる。
#[test]
fn fitted_size_is_rounded_to_the_nearest_integer_and_a_half_goes_up() {
    let sheet = SheetSize::new(1000, 800).unwrap();

    assert_eq!(sheet.fitted(3000, 1001), (1000, 334));
    assert_eq!(sheet.fitted(2000, 801), (1000, 401));
    assert_eq!(sheet.fitted(801, 1600), (401, 800));
    assert_eq!(sheet.fitted(3001, 1502), (1000, 500));
}

// 台紙に合わせた画像の辺は、1pxより小さくならない。
#[test]
fn fitted_size_has_at_least_one_pixel_on_each_side() {
    let sheet = SheetSize::new(10, 10).unwrap();

    assert_eq!(sheet.fitted(16384, 1), (10, 1));
    assert_eq!(sheet.fitted(1, 16384), (1, 10));
}

// A4の規定値の寸法の台紙は144dpiで、はがきの規定値の寸法の台紙は288dpiである。縦と横を入れ替えた寸法でも、同じである。
#[test]
fn sheet_with_the_size_of_the_a4_or_the_postcard_preset_has_the_dpi_of_the_preset() {
    for (width, height, dpi) in [
        (1192, 1684, 144),
        (1684, 1192, 144),
        (1134, 1678, 288),
        (1678, 1134, 288),
    ] {
        let size = SheetSize::new(width, height).unwrap();

        assert_eq!(size.dpi(), dpi, "{width}x{height}");
    }
}

// dpiを持たない規定値の寸法の台紙と、規定値でない寸法の台紙は、144dpiである。幅だけ、高さだけが、はがきの規定値と同じ台紙も、144dpiである。
#[test]
fn sheet_with_another_size_has_144_dpi() {
    for (width, height) in [
        (1200, 1600),
        (1000, 1000),
        (480, 420),
        (1134, 1600),
        (1200, 1678),
        (1134, 1134),
        (1678, 1678),
    ] {
        let size = SheetSize::new(width, height).unwrap();

        assert_eq!(size.dpi(), 144, "{width}x{height}");
    }
}
