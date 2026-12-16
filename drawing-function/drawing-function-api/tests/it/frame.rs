use drawing_function_api::{FrameSize, limits};

// 枠の大きさは、幅と高さがどちらも1から16384までのときに作れ、その幅と高さを返す。
#[test]
fn a_frame_size_is_made_from_a_width_and_a_height_from_1_to_16384() {
    for (width, height) in [
        (1., 1.),
        (16384., 1.),
        (1., 16384.),
        (16384., 16384.),
        (300., 200.),
    ] {
        let frame = FrameSize::new(width, height).unwrap();

        assert_eq!((frame.width(), frame.height()), (width, height));
    }
}

// 枠の大きさは、1から16384までの小数を持てる。
#[test]
fn a_frame_size_holds_fractions_from_1_to_16384() {
    let frame = FrameSize::new(1.25, 16383.99).unwrap();

    assert_eq!((frame.width(), frame.height()), (1.25, 16383.99));
}

// 幅か高さが1より小さいか16384より大きい枠の大きさは、作れない。
#[test]
fn a_frame_size_with_a_side_below_1_or_above_16384_cannot_be_made() {
    for (width, height) in [
        (0.99, 1.),
        (1., 0.),
        (16384.01, 1.),
        (1., 16385.),
        (-1., -1.),
        (f64::MAX, 5.),
    ] {
        assert_eq!(FrameSize::new(width, height), None, "{width} x {height}");
    }
}

// 幅か高さが無限大かNaNの枠の大きさは、作れない。
#[test]
fn a_frame_size_with_an_infinite_or_nan_side_cannot_be_made() {
    for (width, height) in [
        (f64::INFINITY, 1.),
        (1., f64::NEG_INFINITY),
        (f64::NAN, 1.),
        (1., f64::NAN),
    ] {
        assert_eq!(FrameSize::new(width, height), None, "{width} x {height}");
    }
}

// 枠の大きさの範囲は、APIの上限の値である。
#[test]
fn the_range_of_a_frame_size_is_a_limit_of_the_api() {
    assert_eq!(
        (limits::FRAME_SIZE_MIN, limits::FRAME_SIZE_MAX),
        (1., 16384.)
    );
}

// 枠の比は、幅を高さで割った値である。
#[test]
fn the_aspect_ratio_of_a_frame_is_its_width_divided_by_its_height() {
    let ratio = |width, height| FrameSize::new(width, height).unwrap().aspect_ratio();

    assert_eq!(ratio(300., 200.), 1.5);
    assert_eq!(ratio(1., 16384.), 1. / 16384.);
    assert_eq!(ratio(16384., 1.), 16384.);
    assert_eq!(ratio(2.5, 2.), 1.25);
}
