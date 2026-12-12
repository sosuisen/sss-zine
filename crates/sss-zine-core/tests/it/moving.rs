use sss_zine_core::{Event, Model, SelectedEvent, Selection};
use tempfile::TempDir;

use super::images::{drop_at, model_with_sheet, png};
use super::selection::model_with_images;

fn move_selected(model: &mut Model, x: f32, y: f32) {
    model
        .selected_mut()
        .expect("an object is selected")
        .handle(SelectedEvent::Dragged { x, y });
}

fn positions(model: &Model) -> Vec<(i32, i32)> {
    model
        .sheet()
        .unwrap()
        .images()
        .iter()
        .map(|image| (image.x(), image.y()))
        .collect()
}

// 選択されている画像を動かすと、画像の左上が、渡した点に来る。
#[test]
fn selected_image_moves_to_the_given_point() {
    let dir = TempDir::new().unwrap();
    let (mut model, _) = model_with_images(&dir, 1);

    move_selected(&mut model, 120., 45.);

    assert_eq!(positions(&model), [(120, 45)]);
}

// 渡した点は、いちばん近い整数のピクセルに丸められる。
#[test]
fn point_of_a_move_is_rounded_to_the_nearest_pixel() {
    let dir = TempDir::new().unwrap();
    let (mut model, _) = model_with_images(&dir, 1);

    move_selected(&mut model, 10.4, 10.6);

    assert_eq!(positions(&model), [(10, 11)]);
}

// 画像は、台紙の外へも動かせる。左上が負の座標でもよい。
#[test]
fn selected_image_can_move_outside_the_sheet() {
    let dir = TempDir::new().unwrap();
    let (mut model, _) = model_with_images(&dir, 1);

    move_selected(&mut model, -300., 5000.);

    assert_eq!(positions(&model), [(-300, 5000)]);
}

// 動くのは、選択されている画像だけである。ほかの画像の位置も、重ね順も、選択も変わらない。3枚のうち1枚目を選択して動かす。
#[test]
fn only_the_selected_image_moves() {
    let dir = TempDir::new().unwrap();
    let (mut model, ids) = model_with_images(&dir, 3);
    model.handle(Event::ObjectClicked(ids[0]));
    let before = positions(&model);

    move_selected(&mut model, 1., 2.);

    assert_eq!(positions(&model), [(1, 2), before[1], before[2]]);
    let after: Vec<_> = model
        .sheet()
        .unwrap()
        .images()
        .iter()
        .map(|image| image.id())
        .collect();
    assert_eq!(after, ids);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
}

// 何も選択されていないときは、選択中のオブジェクトへのイベントを送る窓口が、取り出せない。台紙を作る前と、台紙を作った直後で確かめる。
#[test]
fn no_selected_object_is_handed_out_while_nothing_is_selected() {
    let dir = TempDir::new().unwrap();

    assert!(Model::new(dir.path()).selected_mut().is_none());
    assert!(model_with_sheet(dir.path()).selected_mut().is_none());
}

// 画像は、自分の四角の中の点を含む。左上の角は含み、右下の角は含まない。幅が20pxで高さが10pxの画像を、左上が(100, 50)になるように置いて確かめる。
#[test]
fn image_contains_the_points_inside_its_rectangle() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 20, 10);
    drop_at(&mut model, &file, 110., 55.);
    let image = &model.sheet().unwrap().images()[0];
    assert_eq!((image.x(), image.y()), (100, 50));

    assert!(image.contains((100., 50.)));
    assert!(image.contains((119.5, 59.5)));
    assert!(!image.contains((99.5, 55.)));
    assert!(!image.contains((120., 55.)));
    assert!(!image.contains((110., 49.5)));
    assert!(!image.contains((110., 60.)));
}
