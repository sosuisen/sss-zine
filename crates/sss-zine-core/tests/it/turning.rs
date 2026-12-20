use sss_zine_core::{Model, ObjectGeometry, SelectedEvent};

use super::moving::{first_object, turned_image};
use super::saving::written;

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

fn point_toward(degrees: f32) -> (f32, f32) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let center = (110., 55.);
    (center.0 + 80. * sin, center.1 - 80. * cos)
}

fn turn_toward(model: &mut Model, point: (f32, f32), offset: f64, by_15: bool) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::TurnedToward {
            x: point.0,
            y: point.1,
            offset,
            by_15,
        });
}

// 回転のハンドルを引くと、角度は、中心からポインターへの向きから、ドラッグの始めに覚えた差を引いたものになり、0.1度に丸められる。向きが47.26度で、差が12.5度なら、角度は34.8度である。
#[test]
fn turning_toward_the_pointer_gives_the_direction_less_the_offset() {
    let mut model = turned_image(0);
    let point = point_toward(47.26);

    turn_toward(&mut model, point, 12.5, false);

    assert_eq!(first_object(&model).rotation().tenths(), 348);
}

// 向きから差を引いた角度が範囲の外に出ると、一回りして、-180より大きく180以下に収まる。向きが-170度で差が20度なら170度に、向きが170度で差が-20度なら-170度になり、ちょうど-180度なら180度になる。
#[test]
fn turned_angle_wraps_into_the_range_above_minus_180_and_up_to_180() {
    let mut model = turned_image(0);

    turn_toward(&mut model, point_toward(-170.), 20., false);
    assert_eq!(first_object(&model).rotation().tenths(), 1700);

    turn_toward(&mut model, point_toward(170.), -20., false);
    assert_eq!(first_object(&model).rotation().tenths(), -1700);

    turn_toward(&mut model, point_toward(-90.), 90., false);
    assert_eq!(first_object(&model).rotation().tenths(), 1800);
}

// Shiftを押しているとき、角度は、いちばん近い15度の倍数に丸められる。差を引いたあとに丸めるので、向きが64度で差が10度なら、54度は60度になる。
#[test]
fn turning_by_15_rounds_the_angle_to_the_nearest_multiple_of_15() {
    let mut model = turned_image(0);

    turn_toward(&mut model, point_toward(64.), 10., true);
    assert_eq!(first_object(&model).rotation().tenths(), 600);

    turn_toward(&mut model, point_toward(-96.), 0., true);
    assert_eq!(first_object(&model).rotation().tenths(), -900);
}

// ポインターがちょうど枠の中心にあるとき、回転のハンドルを引いても、角度は変わらない。
#[test]
fn turning_toward_the_center_keeps_the_angle() {
    let mut model = turned_image(450);

    turn_toward(&mut model, (110., 55.), 0., false);

    assert_eq!(first_object(&model).rotation().tenths(), 450);
}

// 回転のハンドルで回すのは、描き手の操作である。保存の失敗の表示は消える。
#[test]
fn turning_with_the_handle_forgets_a_failed_save() {
    let mut model = turned_image(0);
    written(&mut model, false);
    assert!(model.has_save_failed());

    turn_toward(&mut model, point_toward(30.), 0., false);

    assert!(!model.has_save_failed());
}

// 差がとても大きくても、角度は、一回りした分を除いて、正しく範囲に収まる。向きが30度で、差が-3,600,000,000度なら、角度は30度である。
#[test]
fn huge_offset_still_wraps_into_the_range() {
    let mut model = turned_image(0);

    turn_toward(&mut model, point_toward(30.), -3.6e9, false);

    assert_eq!(first_object(&model).rotation().tenths(), 300);
}
