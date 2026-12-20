use sss_zine_core::{Effect, Event, FileEffect, Model, Selection};
use sss_zine_document::{Object, ObjectId};

use super::drawing::{add_drawing, drawing, model_with_functions};
use super::images::{drop_at, images_of, model_with_sheet, png};
use super::moving::turned_image;
use super::text::add_text;

const NOWHERE: (f32, f32) = (900., 700.);

fn press(model: &mut Model, (x, y): (f32, f32)) -> Vec<Effect> {
    model.handle(Event::SheetPressed { x, y, random: 9 })
}

fn model_with_images_at(centers: &[(f32, f32)]) -> (Model, Vec<ObjectId>) {
    let mut model = model_with_sheet();
    let file = png("sample.png", 20, 10);
    for &(x, y) in centers {
        drop_at(&mut model, &file, x, y);
    }
    let ids = images_of(&model).iter().map(|image| image.id()).collect();
    (model, ids)
}

fn center_of(object: &Object) -> (f32, f32) {
    (
        object.x() as f32 + object.width() as f32 / 2.,
        object.y() as f32 + object.height() as f32 / 2.,
    )
}

// 台紙の上でオブジェクトを押すと、そのオブジェクトが選択される。2枚目が選択されているときに、1枚目を押して確かめる。
#[test]
fn pressing_an_object_selects_it() {
    let (mut model, ids) = model_with_images_at(&[(100., 100.), (300., 100.)]);

    let effects = press(&mut model, (100., 100.));

    assert_eq!(effects, []);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
}

// 重なっている所を押すと、いちばん上のオブジェクトが選択される。
#[test]
fn pressing_overlapping_objects_selects_the_top_one() {
    let (mut model, ids) = model_with_images_at(&[(100., 100.), (105., 100.)]);
    press(&mut model, NOWHERE);

    press(&mut model, (103., 100.));

    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));
}

// 選択されているオブジェクトの上に別のオブジェクトが重なっていても、重なっている所を押すと、選択されているオブジェクトのままである。下にある選択したオブジェクトを、つかめるようにするためである。
#[test]
fn pressing_the_selected_object_under_another_keeps_it_selected() {
    let (mut model, ids) = model_with_images_at(&[(100., 100.), (105., 100.)]);
    model.handle(Event::ObjectClicked(ids[0]));

    let effects = press(&mut model, (103., 100.));

    assert_eq!(effects, []);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
}

// オブジェクトのない台紙の上や、台紙の外を押すと、選択が外れる。
#[test]
fn pressing_where_no_object_is_clears_the_selection() {
    for point in [NOWHERE, (-10., -10.), (100_000., 50.)] {
        let (mut model, _) = model_with_images_at(&[(100., 100.)]);

        let effects = press(&mut model, point);

        assert_eq!(effects, []);
        assert_eq!(model.selection(), Selection::NoSelection, "{point:?}");
    }
}

// 回転したオブジェクトの当たりは、回転した枠である。幅20px、高さ10pxで、中心が(110, 55)の画像を90度回して確かめる。回った枠の中は当たり、回す前の枠にだけある所は当たらない。
#[test]
fn turned_object_is_hit_inside_its_turned_frame() {
    let mut inside = turned_image(900);
    press(&mut inside, NOWHERE);
    let id = inside.sheet().unwrap().objects()[0].id();

    press(&mut inside, (110., 46.));

    assert_eq!(inside.selection(), Selection::ImageSelected(id));
    press(&mut inside, (102., 55.));
    assert_eq!(inside.selection(), Selection::NoSelection);
}

// テキストオブジェクトを押すと、そのテキストオブジェクトが選択される。
#[test]
fn pressing_a_text_selects_it() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    press(&mut model, (-10., -10.));
    let center = center_of(&model.sheet().unwrap().objects()[0]);

    press(&mut model, center);

    assert_eq!(model.selection(), Selection::TextSelected(text));
}

// 描画オブジェクトを押すと、パネルで選んだときと同じく選択され、`usage`を呼ぶエフェクトが返る。
#[test]
fn pressing_a_drawing_selects_it_and_calls_usage() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));
    let object = model.sheet().unwrap().objects()[0].clone();
    press(&mut model, (-10., -10.));

    let effects = press(&mut model, center_of(&object));

    assert_eq!(model.selection(), Selection::DrawingSelected(object.id()));
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::File(FileEffect::CallUsage { .. })]
        ),
        "{effects:?}"
    );
}

// 選択されているオブジェクトを押しても、選択も台紙も変わらず、エフェクトも返らない。
#[test]
fn pressing_the_selected_object_changes_nothing() {
    let (mut model, ids) = model_with_images_at(&[(100., 100.)]);
    let before = images_of(&model);

    let effects = press(&mut model, (100., 100.));

    assert_eq!(effects, []);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
    assert_eq!(images_of(&model), before);
}
