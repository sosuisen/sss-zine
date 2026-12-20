use sss_zine_core::{Event, Model, ObjectGeometry, SelectedEvent, Selection};
use sss_zine_document::{Object, Rotation};

use super::images::{drop_at, images_of, model_with_sheet, png};
use super::selection::model_with_images;

fn move_selected(model: &mut Model, x: f32, y: f32) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::Dragged { x, y });
}

fn positions(model: &Model) -> Vec<(f64, f64)> {
    images_of(model)
        .iter()
        .map(|image| (image.x(), image.y()))
        .collect()
}

// 選択されている画像を動かすと、画像の左上が、渡した点に来る。
#[test]
fn selected_image_moves_to_the_given_point() {
    let (mut model, _) = model_with_images(1);

    move_selected(&mut model, 120., 45.);

    assert_eq!(positions(&model), [(120., 45.)]);
}

// 渡した点は、いちばん近い整数のピクセルに丸められる。
#[test]
fn point_of_a_move_is_rounded_to_the_nearest_pixel() {
    let (mut model, _) = model_with_images(1);

    move_selected(&mut model, 10.4, 10.6);

    assert_eq!(positions(&model), [(10., 11.)]);
}

// 画像は、台紙の外へも動かせる。左上が負の座標でもよい。
#[test]
fn selected_image_can_move_outside_the_sheet() {
    let (mut model, _) = model_with_images(1);

    move_selected(&mut model, -300., 5000.);

    assert_eq!(positions(&model), [(-300., 5000.)]);
}

// 動くのは、選択されている画像だけである。ほかの画像の位置も、重ね順も、選択も変わらない。3枚のうち1枚目を選択して動かす。
#[test]
fn only_the_selected_image_moves() {
    let (mut model, ids) = model_with_images(3);
    model.handle(Event::ObjectClicked(ids[0]));
    let before = positions(&model);

    move_selected(&mut model, 1., 2.);

    assert_eq!(positions(&model), [(1., 2.), before[1], before[2]]);
    let after: Vec<_> = images_of(&model).iter().map(|image| image.id()).collect();
    assert_eq!(after, ids);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
}

// 何も選択されていないときは、選択中のオブジェクトへのイベントを送る窓口が、取り出せない。台紙を作る前と、台紙を作った直後で確かめる。
#[test]
fn no_selected_object_is_handed_out_while_nothing_is_selected() {
    assert!(Model::new(None).selected_mut().is_none());
    assert!(model_with_sheet().selected_mut().is_none());
}

// 画像は、自分の四角の中の点を含む。左上の角は含み、右下の角は含まない。幅が20pxで高さが10pxの画像を、左上が(100, 50)になるように置いて確かめる。
#[test]
fn image_contains_the_points_inside_its_rectangle() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 20, 10);
    drop_at(&mut model, &file, 110., 55.);
    let image = &model.sheet().unwrap().objects()[0];
    assert_eq!((image.x(), image.y()), (100., 50.));

    assert!(image.contains((100., 50.)));
    assert!(image.contains((119.5, 59.5)));
    assert!(!image.contains((99.5, 55.)));
    assert!(!image.contains((120., 55.)));
    assert!(!image.contains((110., 49.5)));
    assert!(!image.contains((110., 60.)));
}

pub(super) fn turned_image(tenths: i32) -> Model {
    let mut model = model_with_sheet();
    let file = png("sample.png", 20, 10);
    drop_at(&mut model, &file, 110., 55.);
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::RotationChanged(
            Rotation::new(tenths).unwrap(),
        ));
    model
}

pub(super) fn first_object(model: &Model) -> &Object {
    &model.sheet().unwrap().objects()[0]
}

// 90度回した画像は、回った四角の中の点を含み、回す前の四角にだけある点を含まない。幅が20pxで高さが10pxの画像を、中心が(110, 55)になるように置いて確かめる。回った四角は、xが105から115、yが45から65である。
#[test]
fn turned_image_contains_the_points_inside_its_turned_rectangle() {
    let model = turned_image(900);
    let image = first_object(&model);

    assert!(image.contains((110., 46.)));
    assert!(image.contains((114.5, 64.5)));
    assert!(!image.contains((102., 55.)));
    assert!(!image.contains((118., 55.)));
}

fn assert_point_near(actual: (f32, f32), expected: (f32, f32)) {
    assert!(
        (actual.0 - expected.0).abs() < 0.001 && (actual.1 - expected.1).abs() < 0.001,
        "{actual:?} is not {expected:?}"
    );
}

// 回す前の枠の点は、枠の中心のまわりに、角度だけ時計回りに回った所に来る。回った点を逆に回すと、元の点に戻る。中心が(110, 55)の画像の左上の角は、90度で(115, 45)に、-90度で(105, 65)に、180度で(120, 60)に来る。
#[test]
fn point_of_the_frame_turns_around_the_center_of_the_frame() {
    for (tenths, expected) in [(900, (115., 45.)), (-900, (105., 65.)), (1800, (120., 60.))] {
        let model = turned_image(tenths);
        let image = first_object(&model);

        let turned = image.turned((100., 50.));

        assert_point_near(turned, expected);
        assert_point_near(image.unturned(turned), (100., 50.));
    }
}

fn flipped(mut model: Model, horizontally: bool, vertically: bool) -> Model {
    let mut selected = model.selected_mut().expect("an object is selected");
    if horizontally {
        selected.handle(SelectedEvent::FlipHorizontallyPressed);
    }
    if vertically {
        selected.handle(SelectedEvent::FlipVerticallyPressed);
    }
    model
}

// 台紙の点から、回転と反転を戻すと、その点に描かれる枠の点になる。中心が(110, 55)で幅20px、高さ10pxの画像の左上の角(100, 50)は、左右反転で(120, 50)に、上下反転で(100, 60)に、両方で(120, 60)に描かれる。左右反転して90度回すと、(115, 65)に描かれる。
#[test]
fn point_on_the_sheet_maps_back_to_the_frame_through_the_turn_and_the_flips() {
    for (tenths, horizontally, vertically, shown) in [
        (0, true, false, (120., 50.)),
        (0, false, true, (100., 60.)),
        (0, true, true, (120., 60.)),
        (900, true, false, (115., 65.)),
    ] {
        let model = flipped(turned_image(tenths), horizontally, vertically);
        let image = first_object(&model);

        assert_point_near(image.frame_point_at(shown), (100., 50.));
    }
}
