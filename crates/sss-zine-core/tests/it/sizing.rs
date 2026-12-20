use sss_zine_core::{Model, ObjectGeometry, ResizeHandle, SelectedEvent};
use sss_zine_document::Rotation;

use super::drawing_file::model_with_a_drawing;
use super::images::model_with_sheet;
use super::moving::{first_object, turned_image};
use super::saving::written;
use super::text::add_text;

fn change_size(model: &mut Model, width: f64, height: f64) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::SizeChanged { width, height });
}

fn last_frame(model: &Model) -> (f64, f64, f64, f64) {
    let object = model.sheet().unwrap().objects().last().unwrap();
    (object.x(), object.y(), object.width(), object.height())
}

// 大きさを変えると、選択している画像、テキストオブジェクト、描画オブジェクトは、その幅と高さになり、左上の角は動かない。
#[test]
fn size_change_gives_the_width_and_height_to_each_kind_of_object() {
    let mut text = model_with_sheet();
    add_text(&mut text);
    for mut model in [turned_image(0), text, model_with_a_drawing().0] {
        let (x, y, ..) = last_frame(&model);

        change_size(&mut model, 250., 40.5);

        assert_eq!(last_frame(&model), (x, y, 250., 40.5));
        assert!(model.has_unsaved_changes());
    }
}

// 回したオブジェクトの大きさを変えると、台紙の上の左上の角（右下のハンドルの向かいの点）は動かない。
#[test]
fn size_change_keeps_the_top_left_corner_of_a_turned_object() {
    let mut model = turned_image(300);
    let corner = first_object(&model).fixed_point(ResizeHandle::BottomRight);

    change_size(&mut model, 200., 50.);

    let image = first_object(&model);
    assert_eq!((image.width(), image.height()), (200., 50.));
    let moved = image.fixed_point(ResizeHandle::BottomRight);
    let distance = (moved.0 - corner.0).hypot(moved.1 - corner.1);
    assert!(distance <= 0.0071, "{distance}");
    assert_eq!(image.rotation(), Rotation::new(300).unwrap());
}

// 今と同じ幅と高さを入れても、保存していない変更にならない。回したオブジェクトでも、位置は変わらない。
#[test]
fn same_size_change_is_not_an_unsaved_change() {
    let mut model = turned_image(300);
    written(&mut model, true);
    let before = last_frame(&model);

    change_size(&mut model, 20., 10.);

    assert!(!model.has_unsaved_changes());
    assert_eq!(last_frame(&model), before);
}

// 幅と高さは10pxより小さくならず、0.01pxに丸められる。
#[test]
fn size_change_stops_at_10_pixels_and_rounds_to_hundredths() {
    let mut model = turned_image(0);

    change_size(&mut model, 3., 12.345_6);

    let image = first_object(&model);
    assert_eq!((image.width(), image.height()), (10., 12.35));
}
