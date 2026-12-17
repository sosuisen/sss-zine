use sss_zine_core::ResizeHandle;

use super::moving::{first_object, turned_image};

fn assert_point_close(actual: (f64, f64), expected: (f64, f64)) {
    assert!(
        (actual.0 - expected.0).abs() < 1e-9 && (actual.1 - expected.1).abs() < 1e-9,
        "{actual:?} is not {expected:?}"
    );
}

// 回したオブジェクトのハンドルの向かいの点（動かさない点）は、回す前の枠の向かいの点を、枠の中心のまわりに回した所にあり、丸めずに得られる。中心が(110, 55)の20x10の画像を30度回すと、右のハンドルの向かいの点（左の辺の真ん中）は(110 - 10 cos 30°, 50)に、右下のハンドルの向かいの点（左上の角）は(110 - 10 cos 30° + 2.5, 50 - 5 cos 30°)に来る。
#[test]
fn fixed_point_of_a_handle_is_the_opposite_point_turned_with_the_object() {
    let model = turned_image(300);
    let image = first_object(&model);
    let cos = 30f64.to_radians().cos();

    assert_point_close(
        image.fixed_point(ResizeHandle::Right),
        (110. - 10. * cos, 50.),
    );
    assert_point_close(
        image.fixed_point(ResizeHandle::BottomRight),
        (110. - 10. * cos + 2.5, 50. - 5. * cos),
    );
}
