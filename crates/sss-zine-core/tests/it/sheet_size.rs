use sss_zine_core::fit_scale;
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

// 縦長の台紙は、縦が表示の領域にちょうど収まる倍率になる。1192px×1684pxの台紙は、1000px×842pxの領域では50%である。
#[test]
fn fit_scale_of_a_tall_sheet_is_set_by_the_height() {
    let size = SheetSize::new(1192, 1684).unwrap();

    assert_eq!(fit_scale(size, 1000., 842.), 0.5);
}

// 横長の台紙は、横が表示の領域にちょうど収まる倍率になる。2000px×1000pxの台紙は、500px×900pxの領域では25%である。
#[test]
fn fit_scale_of_a_wide_sheet_is_set_by_the_width() {
    let size = SheetSize::new(2000, 1000).unwrap();

    assert_eq!(fit_scale(size, 500., 900.), 0.25);
}

// 表示の領域より小さい台紙は、拡大されない。倍率は100%である。
#[test]
fn fit_scale_does_not_enlarge_a_sheet_smaller_than_the_area() {
    let size = SheetSize::new(100, 200).unwrap();

    assert_eq!(fit_scale(size, 1000., 800.), 1.);
}

// 台紙が表示の領域とちょうど同じ大きさのとき、倍率は100%である。
#[test]
fn fit_scale_of_a_sheet_as_large_as_the_area_is_one() {
    let size = SheetSize::new(1000, 800).unwrap();

    assert_eq!(fit_scale(size, 1000., 800.), 1.);
}

// 表示の領域に広さがないとき、倍率は0である。ウィンドウをごく小さくしたときに起きる。
#[test]
fn fit_scale_is_zero_when_the_area_has_no_room() {
    let size = SheetSize::new(100, 100).unwrap();

    for (width, height) in [(0., 500.), (500., 0.), (-10., 500.), (500., -10.)] {
        assert_eq!(fit_scale(size, width, height), 0., "{width} x {height}");
    }
}
