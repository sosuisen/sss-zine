use sss_zine_core::fit_scale;
use sss_zine_document::SheetSize;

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
