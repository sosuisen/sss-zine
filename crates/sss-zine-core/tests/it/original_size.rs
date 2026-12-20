use sss_zine_core::{
    Event, ImageSelectedEvent, Model, ObjectGeometry, ResizeHandle, SelectedEvent,
};
use sss_zine_document::Rotation;

use super::images::{drop_at, model_with_sheet, png};
use super::moving::{first_object, turned_image};
use super::saving::written;

fn change_size(model: &mut Model, width: f64, height: f64) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::SizeChanged { width, height });
}

fn press_original_size(model: &mut Model) {
    model
        .selected_image_mut()
        .expect("an image is selected")
        .handle(ImageSelectedEvent::OriginalSizePressed);
}

fn size(model: &Model) -> (f64, f64) {
    let image = first_object(model);
    (image.width(), image.height())
}

// 大きさを変えた画像で元画像へ戻すを押すと、幅と高さは画像のピクセル数になり、保存していない変更になる。
#[test]
fn original_size_gives_the_pixel_size_to_a_resized_image() {
    let mut model = turned_image(0);
    change_size(&mut model, 250., 40.5);
    written(&mut model, true);

    press_original_size(&mut model);

    assert_eq!(size(&model), (20., 10.));
    assert!(model.has_unsaved_changes());
}

// 回して反転した画像で元画像へ戻すを押しても、台紙の上の左上の角（右下のハンドルの向かいの点）は動かず、角度と反転は残る。
#[test]
fn original_size_keeps_the_top_left_corner_the_rotation_and_the_flip() {
    let mut model = turned_image(300);
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::FlipHorizontallyPressed);
    change_size(&mut model, 200., 50.);
    let corner = first_object(&model).fixed_point(ResizeHandle::BottomRight);

    press_original_size(&mut model);

    let image = first_object(&model);
    assert_eq!((image.width(), image.height()), (20., 10.));
    let moved = image.fixed_point(ResizeHandle::BottomRight);
    let distance = (moved.0 - corner.0).hypot(moved.1 - corner.1);
    assert!(distance <= 0.0071, "{distance}");
    assert_eq!(image.rotation(), Rotation::new(300).unwrap());
    assert!(image.is_flipped_horizontally());
    assert!(!image.is_flipped_vertically());
}

// 画像がすでにピクセル数の大きさなら、元画像へ戻すを押しても、位置は変わらず、保存していない変更にならない。
#[test]
fn original_size_of_an_image_at_its_pixel_size_is_not_an_unsaved_change() {
    let mut model = turned_image(300);
    written(&mut model, true);
    let image = first_object(&model);
    let before = (image.x(), image.y(), image.width(), image.height());

    press_original_size(&mut model);

    let image = first_object(&model);
    assert_eq!(
        (image.x(), image.y(), image.width(), image.height()),
        before
    );
    assert!(!model.has_unsaved_changes());
}

// 台紙より大きく、台紙に合わせて縮めて置いた画像は、元画像へ戻すで、縮める前のピクセル数の大きさになる。
#[test]
fn original_size_of_an_image_fitted_to_the_sheet_is_its_pixel_size() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("wide.png", 2000, 400), 300., 200.);
    assert_eq!(size(&model), (1000., 200.));

    press_original_size(&mut model);

    assert_eq!(size(&model), (2000., 400.));
}

// 幅と高さが10pxより小さい画像は、大きさを変えたあとに元画像へ戻すを押すと、10px×10pxで止まる。縦横比固定がオフでもオンでも同じである。
#[test]
fn original_size_of_an_image_under_10_pixels_stops_at_10_pixels_with_either_keep_ratio() {
    for keeps_ratio in [false, true] {
        let mut model = model_with_sheet();
        model.handle(Event::KeepsRatioChosen(keeps_ratio));
        drop_at(&mut model, &png("tiny.png", 5, 5), 300., 200.);
        change_size(&mut model, 200., 50.);

        press_original_size(&mut model);

        assert_eq!(size(&model), (10., 10.), "{keeps_ratio}");
    }
}
