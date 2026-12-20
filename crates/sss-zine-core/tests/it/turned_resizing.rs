use drawing_function_api::FrameSize;
use sss_zine_core::{
    DrawingSelectedEvent, ImageSelectedEvent, Model, ObjectGeometry, ResizeHandle, SelectedEvent,
    TextSelectedEvent,
};
use sss_zine_document::Rotation;

use super::drawing_file::model_with_a_drawing;
use super::drawing_resizing::frames_of_draws;
use super::images::model_with_sheet;
use super::moving::{first_object, turned_image};
use super::text::add_text;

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

fn resize_freely(model: &mut Model, handle: ResizeHandle, to: (f64, f64), fixed: (f64, f64)) {
    model
        .selected_image_mut()
        .expect("an image is selected")
        .handle(ImageSelectedEvent::ResizedFreely {
            handle,
            x: to.0 as f32,
            y: to.1 as f32,
            fixed,
        });
}

fn along_the_turn(from: (f64, f64), degrees: f64, across: f64, down: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (
        from.0 + across * cos - down * sin,
        from.1 + across * sin + down * cos,
    )
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

// 30度回した画像の右のハンドルを引くと、左の辺の真ん中は台紙の上で動かず、幅は、動かさない点からポインターまでの、画像の向きに沿った長さを0.01に丸めたものになる。高さは変わらない。動かさない点のずれは、0.007ピクセルまでである。
#[test]
fn right_handle_of_a_turned_image_keeps_the_middle_of_the_left_side() {
    let mut model = turned_image(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::Right);

    let to = along_the_turn(fixed, 30., 37.123, 7.);
    resize_freely(&mut model, ResizeHandle::Right, to, fixed);

    let image = first_object(&model);
    assert_eq!((image.width(), image.height()), (37.12, 10.));
    let moved = distance(image.fixed_point(ResizeHandle::Right), fixed);
    assert!(moved <= 0.0071, "{moved}");
}

// 30度回した画像の右下のハンドルを引くと、左上の角は台紙の上で動かず、幅と高さは、それぞれ画像の向きに沿った長さになる。
#[test]
fn corner_handle_of_a_turned_image_keeps_the_opposite_corner() {
    let mut model = turned_image(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::BottomRight);

    let to = along_the_turn(fixed, 30., 41.004, 23.456);
    resize_freely(&mut model, ResizeHandle::BottomRight, to, fixed);

    let image = first_object(&model);
    assert_eq!((image.width(), image.height()), (41., 23.46));
    let moved = distance(image.fixed_point(ResizeHandle::BottomRight), fixed);
    assert!(moved <= 0.0071, "{moved}");
}

// 1回のドラッグの間に何度ポインターが動いても、新しい枠は、ドラッグの始めの動かさない点から決まる。ずれは積もらず、最後の枠の動かさない点は、始めの点から0.007ピクセルまでである。
#[test]
fn many_moves_in_one_drag_do_not_pile_up_the_rounding() {
    let mut model = turned_image(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::TopLeft);

    for step in 1..=50 {
        let reach = 20. + f64::from(step) * 1.337;
        let to = along_the_turn(fixed, 30., -reach, -reach * 0.61);
        resize_freely(&mut model, ResizeHandle::TopLeft, to, fixed);
    }

    let moved = distance(
        first_object(&model).fixed_point(ResizeHandle::TopLeft),
        fixed,
    );
    assert!(moved <= 0.0071, "{moved}");
}

fn resize_keeping_ratio(
    model: &mut Model,
    handle: ResizeHandle,
    to: (f64, f64),
    fixed: (f64, f64),
    ratio: (f64, f64),
) {
    model
        .selected_image_mut()
        .expect("an image is selected")
        .handle(ImageSelectedEvent::Resized {
            handle,
            x: to.0 as f32,
            y: to.1 as f32,
            ratio,
            fixed,
        });
}

// 30度回した画像の角のハンドルで比を保つリサイズをすると、画像の向きに沿って、遠くへ届いたほうに合わせて、比を保って大きくなる。向かいの角は動かない。20x10の画像の右下のハンドルを、向きに沿って右へ41、下へ15の所に引くと、41x20.5になる。
#[test]
fn ratio_kept_resize_of_a_turned_image_follows_its_angle() {
    let mut model = turned_image(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::BottomRight);

    let to = along_the_turn(fixed, 30., 41., 15.);
    resize_keeping_ratio(&mut model, ResizeHandle::BottomRight, to, fixed, (20., 10.));

    let image = first_object(&model);
    assert_eq!((image.width(), image.height()), (41., 20.5));
    let moved = distance(image.fixed_point(ResizeHandle::BottomRight), fixed);
    assert!(moved <= 0.0071, "{moved}");
}

// 30度回した画像の辺のハンドルで比を保つリサイズをすると、画像の向きに沿って、つかんだ辺はポインターに合い、もう一方の向きは比で変わる。向かいの辺の真ん中は動かず、枠の中心は、向かいの辺の真ん中から、つかんだ向きへ伸びる線の上にある。20x10の画像の右のハンドルを向きに沿って右へ41の所に引くと41x20.5に、上のハンドルを上へ15の所に引くと30x15になる。
#[test]
fn side_handle_of_a_turned_image_keeps_the_ratio_around_its_center_line() {
    let cases = [
        (ResizeHandle::Right, (41., 7.), (41., 20.5), (20.5, 0.)),
        (ResizeHandle::Top, (5., -15.), (30., 15.), (0., -7.5)),
    ];

    for (handle, reach, size, to_center) in cases {
        let mut model = turned_image(300);
        let fixed = first_object(&model).fixed_point(handle);

        let to = along_the_turn(fixed, 30., reach.0, reach.1);
        resize_keeping_ratio(&mut model, handle, to, fixed, (20., 10.));

        let image = first_object(&model);
        assert_eq!((image.width(), image.height()), size, "{handle:?}");
        let moved = distance(image.fixed_point(handle), fixed);
        assert!(moved <= 0.0071, "{handle:?} {moved}");
        let center = (
            image.x() + image.width() / 2.,
            image.y() + image.height() / 2.,
        );
        let expected = along_the_turn(fixed, 30., to_center.0, to_center.1);
        let off = distance(center, expected);
        assert!(off <= 0.0071, "{handle:?} {off}");
    }
}

fn turned_text(tenths: i32) -> Model {
    let mut model = model_with_sheet();
    add_text(&mut model);
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::RotationChanged(
            Rotation::new(tenths).unwrap(),
        ));
    model
}

// 45度回したテキストオブジェクトの左のハンドルを引くと、右の辺の真ん中は台紙の上で動かず、幅は、テキストの向きに沿った長さになる。高さは変わらない。
#[test]
fn left_handle_of_a_turned_text_keeps_the_middle_of_the_right_side() {
    let mut model = turned_text(450);
    let fixed = first_object(&model).fixed_point(ResizeHandle::Left);

    let to = along_the_turn(fixed, 45., -437.214, 9.);
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::Resized {
            handle: ResizeHandle::Left,
            x: to.0 as f32,
            y: to.1 as f32,
            fixed,
        });

    let text = first_object(&model);
    assert_eq!((text.width(), text.height()), (437.21, 100.));
    let moved = distance(text.fixed_point(ResizeHandle::Left), fixed);
    assert!(moved <= 0.0071, "{moved}");
}

fn turned_drawing(tenths: i32) -> Model {
    let (mut model, _) = model_with_a_drawing();
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::RotationChanged(
            Rotation::new(tenths).unwrap(),
        ));
    model
}

// 30度回した描画オブジェクトの上のハンドルを、比を保たずに引くと、下の辺の真ん中は台紙の上で動かず、高さは、描画オブジェクトの向きに沿った長さになる。幅は変わらない。
#[test]
fn top_handle_of_a_turned_drawing_keeps_the_middle_of_the_bottom_side() {
    let mut model = turned_drawing(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::Top);

    let to = along_the_turn(fixed, 30., 5., -133.333);
    let effects = model
        .selected_drawing_mut()
        .expect("a drawing is selected")
        .handle(DrawingSelectedEvent::ResizedFreely {
            handle: ResizeHandle::Top,
            x: to.0 as f32,
            y: to.1 as f32,
            fixed,
        });

    assert_eq!(effects, []);
    let drawing = first_object(&model);
    assert_eq!((drawing.width(), drawing.height()), (200., 133.33));
    let moved = distance(drawing.fixed_point(ResizeHandle::Top), fixed);
    assert!(moved <= 0.0071, "{moved}");
}

// 30度回した描画オブジェクトの左上のハンドルで比を保つリサイズをすると、描画オブジェクトの向きに沿って比を保って大きくなり、右下の角は動かない。プラグインは呼ばない。200x100の描画オブジェクトを、向きに沿って左へ300、上へ90の所に引くと、300x150になる。
#[test]
fn ratio_kept_resize_of_a_turned_drawing_follows_its_angle() {
    let mut model = turned_drawing(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::TopLeft);

    let to = along_the_turn(fixed, 30., -300., -90.);
    let effects = model
        .selected_drawing_mut()
        .expect("a drawing is selected")
        .handle(DrawingSelectedEvent::Resized {
            handle: ResizeHandle::TopLeft,
            x: to.0 as f32,
            y: to.1 as f32,
            ratio: (200., 100.),
            fixed,
        });

    assert_eq!(effects, []);
    let drawing = first_object(&model);
    assert_eq!((drawing.width(), drawing.height()), (300., 150.));
    let moved = distance(drawing.fixed_point(ResizeHandle::TopLeft), fixed);
    assert!(moved <= 0.0071, "{moved}");
}

// 30度回した画像の右のハンドルを、左の辺を越えて引いても、幅は、画像の向きに沿って10ピクセルで止まり、左の辺の真ん中は動かない。
#[test]
fn turned_image_stops_at_10_pixels_along_its_angle() {
    let mut model = turned_image(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::Right);

    let to = along_the_turn(fixed, 30., -25., 3.);
    resize_freely(&mut model, ResizeHandle::Right, to, fixed);

    let image = first_object(&model);
    assert_eq!((image.width(), image.height()), (10., 10.));
    let moved = distance(image.fixed_point(ResizeHandle::Right), fixed);
    assert!(moved <= 0.0071, "{moved}");
}

// 回した描画オブジェクトでも、ハンドルを離したとき、大きさがドラッグの前と違えば、今の枠の大きさで`draw`を呼ぶ。
#[test]
fn release_after_a_turned_resize_calls_draw_with_the_new_size() {
    let mut model = turned_drawing(300);
    let fixed = first_object(&model).fixed_point(ResizeHandle::Right);
    let to = along_the_turn(fixed, 30., 240., 0.);
    let mut drawing = model.selected_drawing_mut().expect("a drawing is selected");
    drawing.handle(DrawingSelectedEvent::ResizedFreely {
        handle: ResizeHandle::Right,
        x: to.0 as f32,
        y: to.1 as f32,
        fixed,
    });

    let effects = drawing.handle(DrawingSelectedEvent::ResizeEnded { from: (200., 100.) });

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(240., 100.)]);
}
