//! The tests of the dispatcher.

use std::{
    fs,
    path::{Path, PathBuf},
};

use sss_zine_core::{Event, Model, SelectedEvent, Selection, SheetSize, TextSelectedEvent};
use sss_zine_dispatcher::Dispatcher;
use sss_zine_infra::Infra;
use tempfile::TempDir;

fn start(settings_dir: &Path) -> (Model, Dispatcher) {
    let infra = Infra::new(settings_dir);
    let model = Model::new(infra.read_settings().as_deref());
    (model, Dispatcher::new(infra))
}

fn start_with_sheet(settings_dir: &Path) -> (Model, Dispatcher) {
    let (mut model, dispatcher) = start(settings_dir);
    dispatcher.dispatch(
        &mut model,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );
    (model, dispatcher)
}

fn png(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    image::RgbImage::new(40, 30).save(&path).unwrap();
    path
}

fn drop_file(model: &mut Model, dispatcher: &Dispatcher, path: PathBuf) {
    dispatcher.dispatch(
        model,
        Event::FilesDropped {
            paths: vec![path],
            at: None,
        },
    );
}

// イベントはモデルに届く。台紙のサイズを選ぶと、台紙ができる。
#[test]
fn event_reaches_the_model() {
    let dir = TempDir::new().unwrap();
    let (mut model, dispatcher) = start(dir.path());

    dispatcher.dispatch(
        &mut model,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );

    let size = model.sheet().unwrap().size();
    assert_eq!((size.width(), size.height()), (800, 600));
}

// モデルが返したエフェクトは、インフラが実行する。台紙のサイズを選ぶと、設定のファイルが書かれ、次の起動で読める。
#[test]
fn effect_of_the_model_is_run_by_the_infra() {
    let dir = TempDir::new().unwrap();
    let (mut model, dispatcher) = start(dir.path());

    dispatcher.dispatch(
        &mut model,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );

    let (next, _) = start(dir.path());
    let last = next.last_sheet_size();
    assert_eq!((last.width(), last.height()), (800, 600));
}

// インフラの答えのイベントは、モデルに戻る。画像のファイルを落とすと、インフラが読んだ中身から、画像が台紙に載る。
#[test]
fn answer_of_the_infra_goes_back_to_the_model() {
    let dir = TempDir::new().unwrap();
    let (mut model, dispatcher) = start_with_sheet(dir.path());

    drop_file(&mut model, &dispatcher, png(dir.path(), "sample.png"));

    let objects = model.sheet().unwrap().objects();
    assert_eq!(objects.len(), 1);
    let image = objects[0].as_image().unwrap();
    assert_eq!((image.width(), image.height()), (40, 30));
}

// 読めないファイルを落としても、台紙は変わらない。
#[test]
fn file_that_cannot_be_read_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut model, dispatcher) = start_with_sheet(dir.path());

    drop_file(&mut model, &dispatcher, dir.path().join("missing.png"));

    assert!(model.sheet().unwrap().objects().is_empty());
    assert_eq!(model.selection(), Selection::NoSelection);
}

// 画像でないファイルを落としても、台紙は変わらない。
#[test]
fn file_that_is_not_an_image_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut model, dispatcher) = start_with_sheet(dir.path());
    let file = dir.path().join("sample.txt");
    fs::write(&file, "sample").unwrap();

    drop_file(&mut model, &dispatcher, file);

    assert!(model.sheet().unwrap().objects().is_empty());
    assert_eq!(model.selection(), Selection::NoSelection);
}

// 選択されているオブジェクトへのイベントは、そのオブジェクトに届く。ドラッグすると、オブジェクトが動く。
#[test]
fn event_for_the_selected_object_reaches_it() {
    let dir = TempDir::new().unwrap();
    let (mut model, dispatcher) = start_with_sheet(dir.path());
    drop_file(&mut model, &dispatcher, png(dir.path(), "sample.png"));

    let selected = model.selected_mut().unwrap();
    dispatcher.dispatch_selected(selected, SelectedEvent::Dragged { x: 12., y: 34. });

    let object = model.selected_object().unwrap();
    assert_eq!((object.x(), object.y()), (12, 34));
}

// 選択されているテキストへのイベントは、そのテキストに届く。文字を打つと、テキストに足される。
#[test]
fn event_for_the_selected_text_reaches_it() {
    let dir = TempDir::new().unwrap();
    let (mut model, dispatcher) = start_with_sheet(dir.path());
    dispatcher.dispatch(&mut model, Event::AddTextPressed);

    let text = model.selected_text_mut().unwrap();
    dispatcher.dispatch_selected_text(text, TextSelectedEvent::CharactersTyped("あa".to_owned()));

    let object = model.selected_object().unwrap();
    assert_eq!(object.as_text().unwrap().text(), "あa");
}
