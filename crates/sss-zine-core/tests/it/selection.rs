use sss_zine_core::{Event, Model, ObjectId, Selection};
use tempfile::TempDir;

use super::images::{drop_at, model_with_sheet, png};

pub(super) fn model_with_images(dir: &TempDir, count: usize) -> (Model, Vec<ObjectId>) {
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 20, 10);
    for _ in 0..count {
        drop_at(&mut model, &file, 500., 400.);
    }
    let ids = model
        .sheet()
        .unwrap()
        .images()
        .iter()
        .map(|image| image.id())
        .collect();
    (model, ids)
}

// オブジェクトパネルで画像をクリックすると、その画像が選択される。2枚の画像を落とした後は、2枚目が選択されている。1枚目をクリックすると、選択は1枚目に替わる。
#[test]
fn clicked_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let (mut model, ids) = model_with_images(&dir, 2);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));

    model.handle(Event::ObjectClicked(ids[0]));

    assert_eq!(model.selection(), Selection::ImageSelected(ids[0]));
}

// すでに選択されている画像をクリックしても、選択も、台紙の上の画像も変わらない。
#[test]
fn clicking_the_selected_image_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut model, ids) = model_with_images(&dir, 2);
    let before = model.sheet().unwrap().images().to_vec();

    model.handle(Event::ObjectClicked(ids[1]));

    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));
    assert_eq!(model.sheet().unwrap().images(), before);
}

// クリックしても、画像の重ね順は変わらない。
#[test]
fn clicking_an_image_keeps_the_stacking_order() {
    let dir = TempDir::new().unwrap();
    let (mut model, ids) = model_with_images(&dir, 3);

    model.handle(Event::ObjectClicked(ids[0]));

    let after: Vec<ObjectId> = model
        .sheet()
        .unwrap()
        .images()
        .iter()
        .map(|image| image.id())
        .collect();
    assert_eq!(after, ids);
}

// 台紙の上にないオブジェクトをクリックするイベントが届くと、panicする。画像が2枚ある別の台紙の、2枚目のIDを、画像が1枚の台紙に渡して確かめる。
#[test]
#[should_panic]
fn object_clicked_event_panics_for_an_object_that_is_not_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let other_dir = TempDir::new().unwrap();
    let (_, other_ids) = model_with_images(&other_dir, 2);
    let (mut model, _) = model_with_images(&dir, 1);

    model.handle(Event::ObjectClicked(other_ids[1]));
}

// 台紙が作られる前にオブジェクトをクリックするイベントが届くと、panicする。
#[test]
#[should_panic]
fn object_clicked_event_panics_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let other_dir = TempDir::new().unwrap();
    let (_, other_ids) = model_with_images(&other_dir, 1);
    let mut model = Model::new(dir.path());

    model.handle(Event::ObjectClicked(other_ids[0]));
}

// 選択されている画像を、モデルから読める。2枚を落とした後は2枚目で、1枚目をクリックした後は1枚目である。
#[test]
fn selected_image_is_the_image_that_the_selection_names() {
    let dir = TempDir::new().unwrap();
    let (mut model, ids) = model_with_images(&dir, 2);
    assert_eq!(model.selected_image().map(|image| image.id()), Some(ids[1]));

    model.handle(Event::ObjectClicked(ids[0]));

    assert_eq!(model.selected_image().map(|image| image.id()), Some(ids[0]));
}

// 何も選択されていないときは、選択されている画像はない。台紙を作る前と、台紙を作った直後で確かめる。
#[test]
fn no_image_is_selected_while_nothing_is_selected() {
    let dir = TempDir::new().unwrap();

    assert!(Model::new(dir.path()).selected_image().is_none());
    assert!(model_with_sheet(dir.path()).selected_image().is_none());
}
