use super::moving::{first_object, turned_image};

fn assert_degrees_close(actual: Option<f64>, expected: f64) {
    let actual = actual.expect("the pointer has a direction");
    assert!(
        (actual - expected).abs() < 1e-4,
        "{actual} is not {expected}"
    );
}

// 枠の中心からポインターへの向きは、真上が0度で、時計回りが正であり、オブジェクトの今の角度にはよらない。中心が(110, 55)の画像を45度回して確かめる。右は90度、真下は180度、左は-90度、真上から時計回りに30度の所は30度である。
#[test]
fn direction_from_the_center_is_zero_straight_up_and_clockwise_is_positive() {
    let model = turned_image(450);
    let image = first_object(&model);
    let (sin, cos) = 30f32.to_radians().sin_cos();

    assert_degrees_close(image.direction_of((110., 20.)), 0.);
    assert_degrees_close(image.direction_of((200., 55.)), 90.);
    assert_degrees_close(image.direction_of((110., 70.)), 180.);
    assert_degrees_close(image.direction_of((3., 55.)), -90.);
    assert_degrees_close(image.direction_of((110. + 40. * sin, 55. - 40. * cos)), 30.);
}

// ポインターがちょうど枠の中心にあるとき、向きはない。
#[test]
fn point_on_the_center_has_no_direction() {
    let model = turned_image(450);

    assert_eq!(first_object(&model).direction_of((110., 55.)), None);
}
