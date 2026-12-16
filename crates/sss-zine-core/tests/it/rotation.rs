use sss_zine_core::Rotation;

// 角度は、10分の1度を1とする整数から作られる。-179.9度から180度までが、角度になる。
#[test]
fn rotation_is_made_from_tenths_of_a_degree() {
    for tenths in [0, 1, -1, 125, -900, 1800, -1799] {
        let rotation = Rotation::new(tenths).unwrap();

        assert_eq!(rotation.tenths(), tenths, "{tenths}");
        assert_eq!(rotation.degrees(), f64::from(tenths) / 10., "{tenths}");
    }
}

// -180度は、180度の角度になる。2つは、同じ向きだからである。
#[test]
fn minus_180_degrees_is_180_degrees() {
    assert_eq!(Rotation::new(-1800), Rotation::new(1800));
    assert_eq!(Rotation::new(-1800).unwrap().tenths(), 1800);
}

// -180度より小さい数と、180度より大きい数は、角度にならない。
#[test]
fn tenths_outside_the_range_are_not_a_rotation() {
    for tenths in [1801, -1801, 3600, i32::MAX, i32::MIN] {
        assert!(Rotation::new(tenths).is_err(), "{tenths}");
    }
}

// 角度の既定の値は、0度である。
#[test]
fn zero_rotation_is_0_degrees() {
    assert_eq!(Rotation::ZERO.tenths(), 0);
}
