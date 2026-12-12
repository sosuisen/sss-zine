use sss_zine_core::{SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset};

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

// 規定値は、A4(144dpi)、3:4、1:1の3つで、この順に並ぶ。
#[test]
fn presets_are_a4_then_three_to_four_then_square() {
    let presets: Vec<_> = SHEET_SIZE_PRESETS
        .iter()
        .map(|preset| (preset.name(), preset.size().width(), preset.size().height()))
        .collect();

    assert_eq!(
        presets,
        [
            ("A4(144dpi)", 1192, 1684),
            ("3:4", 1200, 1600),
            ("1:1", 1000, 1000),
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
