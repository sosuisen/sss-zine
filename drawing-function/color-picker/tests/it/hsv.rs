use color_picker::Hsv;
use freya::prelude::Color;

fn assert_hsv(hsv: Hsv, (hue, saturation, value): (f32, f32, f32)) {
    assert!(
        (hsv.hue() - hue).abs() < 0.01
            && (hsv.saturation() - saturation).abs() < 0.01
            && (hsv.value() - value).abs() < 0.01,
        "{hsv:?}"
    );
}

// 赤、緑、青、黄、シアン、マゼンタの色相は、0度、120度、240度、60度、180度、300度で、彩度と明度は1である。
#[test]
fn pure_colors_have_their_hues_and_full_saturation_and_value() {
    for (rgb, hue) in [
        (Color::from_rgb(255, 0, 0), 0.),
        (Color::from_rgb(0, 255, 0), 120.),
        (Color::from_rgb(0, 0, 255), 240.),
        (Color::from_rgb(255, 255, 0), 60.),
        (Color::from_rgb(0, 255, 255), 180.),
        (Color::from_rgb(255, 0, 255), 300.),
    ] {
        assert_hsv(Hsv::of(rgb), (hue, 1., 1.));
    }
}

// 灰色の彩度は0で、明度は明るさの割合である。黒の明度は0である。
#[test]
fn grey_has_no_saturation_and_black_has_no_value() {
    assert_hsv(Hsv::of(Color::from_rgb(0x99, 0x99, 0x99)), (0., 0., 0.6));
    assert_hsv(Hsv::of(Color::BLACK), (0., 0., 0.));
}

// どのRGBの色も、HSVにして戻すと、元の色になる。各色を17ずつ変えた4096色で確かめる。
#[test]
fn every_color_comes_back_from_hsv() {
    for red in (0..=255).step_by(17) {
        for green in (0..=255).step_by(17) {
            for blue in (0..=255).step_by(17) {
                let rgb = Color::from_rgb(red, green, blue);
                assert_eq!(Hsv::of(rgb).to_rgb(), rgb);
            }
        }
    }
}

// HSVから作った色は、色相、彩度、明度のとおりの色になる。
#[test]
fn hsv_makes_the_color_of_its_hue_saturation_and_value() {
    assert_eq!(Hsv::new(60., 1., 1.).to_rgb(), Color::from_rgb(255, 255, 0));
    assert_eq!(
        Hsv::new(240., 0.5, 1.).to_rgb(),
        Color::from_rgb(128, 128, 255)
    );
    assert_eq!(
        Hsv::new(0., 0., 0.6).to_rgb(),
        Color::from_rgb(153, 153, 153)
    );
    assert_eq!(Hsv::new(200., 1., 0.).to_rgb(), Color::BLACK);
}

// 範囲の外の値は、範囲に収められる。色相は360度で1周する。
#[test]
fn values_out_of_range_are_brought_into_range() {
    let hsv = Hsv::new(420., 1.5, -0.5);

    assert_hsv(hsv, (60., 1., 0.));
    assert_hsv(Hsv::new(360., 1., 1.), (0., 1., 1.));
}
