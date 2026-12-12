//! The tests of the dispatcher.

use std::{
    fs,
    path::{Path, PathBuf},
};

use sss_zine_core::{
    Event, MAX_SAVE_FILE_SIZE, ScreenEffect, SelectedEvent, Selection, SheetSize,
    TextSelectedEvent, read_zine,
};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_infra::Infra;
use tempfile::TempDir;

fn start(settings_dir: &Path) -> (Store, Dispatcher) {
    let infra = Infra::new(settings_dir);
    (Store::new(&infra), Dispatcher::new(infra))
}

fn start_with_sheet(settings_dir: &Path) -> (Store, Dispatcher) {
    let (mut store, dispatcher) = start(settings_dir);
    dispatcher.dispatch(
        &mut store,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );
    (store, dispatcher)
}

fn png(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    image::RgbImage::new(40, 30).save(&path).unwrap();
    path
}

fn drop_file(store: &mut Store, dispatcher: &Dispatcher, path: PathBuf) {
    dispatcher.dispatch(
        store,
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
    let (mut store, dispatcher) = start(dir.path());

    dispatcher.dispatch(
        &mut store,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );

    let size = store.model().sheet().unwrap().size();
    assert_eq!((size.width(), size.height()), (800, 600));
}

// モデルが返したエフェクトは、インフラが実行する。台紙のサイズを選ぶと、設定のファイルが書かれ、次の起動で読める。
#[test]
fn effect_of_the_model_is_run_by_the_infra() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start(dir.path());

    dispatcher.dispatch(
        &mut store,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );

    let (next, _) = start(dir.path());
    let last = next.model().last_sheet_size();
    assert_eq!((last.width(), last.height()), (800, 600));
}

// インフラの答えのイベントは、モデルに戻る。画像のファイルをドロップすると、インフラが読んだ中身から、画像が台紙に載る。
#[test]
fn answer_of_the_infra_goes_back_to_the_model() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());

    drop_file(&mut store, &dispatcher, png(dir.path(), "sample.png"));

    let objects = store.model().sheet().unwrap().objects();
    assert_eq!(objects.len(), 1);
    let image = objects[0].as_image().unwrap();
    assert_eq!((image.width(), image.height()), (40, 30));
}

// 読めないファイルをドロップしても、台紙は変わらない。
#[test]
fn file_that_cannot_be_read_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());

    drop_file(&mut store, &dispatcher, dir.path().join("missing.png"));

    assert!(store.model().sheet().unwrap().objects().is_empty());
    assert_eq!(store.model().selection(), Selection::NoSelection);
}

// 画像でないファイルをドロップしても、台紙は変わらない。
#[test]
fn file_that_is_not_an_image_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let file = dir.path().join("sample.txt");
    fs::write(&file, "sample").unwrap();

    drop_file(&mut store, &dispatcher, file);

    assert!(store.model().sheet().unwrap().objects().is_empty());
    assert_eq!(store.model().selection(), Selection::NoSelection);
}

// 選択されているオブジェクトへのイベントは、そのオブジェクトに届く。ドラッグすると、オブジェクトが動く。
#[test]
fn event_for_the_selected_object_reaches_it() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    drop_file(&mut store, &dispatcher, png(dir.path(), "sample.png"));

    dispatcher
        .selected(&mut store)
        .unwrap()
        .dispatch(SelectedEvent::Dragged { x: 12., y: 34. });

    let object = store.model().selected_object().unwrap();
    assert_eq!((object.x(), object.y()), (12, 34));
}

// 選択されているテキストへのイベントは、そのテキストに届く。文字を打つと、テキストに足される。
#[test]
fn event_for_the_selected_text_reaches_it() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    dispatcher.dispatch(&mut store, Event::AddTextPressed);

    dispatcher
        .selected_text(&mut store)
        .unwrap()
        .dispatch(TextSelectedEvent::CharactersTyped("あa".to_owned()));

    let object = store.model().selected_object().unwrap();
    assert_eq!(object.as_text().unwrap().text(), "あa");
}

// 何も選択されていないときは、選択されているオブジェクトへの道も、テキストへの道も開かない。
#[test]
fn no_way_opens_while_nothing_is_selected() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());

    assert!(dispatcher.selected(&mut store).is_none());
    assert!(dispatcher.selected_text(&mut store).is_none());
}

// 画像が選択されているときは、選択されているテキストへの道は開かない。
#[test]
fn no_way_to_a_text_opens_while_an_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    drop_file(&mut store, &dispatcher, png(dir.path(), "sample.png"));

    assert!(dispatcher.selected(&mut store).is_some());
    assert!(dispatcher.selected_text(&mut store).is_none());
}

// 設定のファイルがないとき、ストアの状態は、台紙がまだなく、前回のサイズが既定値の状態で始まる。
#[test]
fn store_starts_without_a_sheet_and_with_the_default_size() {
    let dir = TempDir::new().unwrap();

    let (store, _) = start(dir.path());

    assert!(store.model().sheet().is_none());
    assert_eq!(store.model().last_sheet_size(), SheetSize::default());
}

// 画面に関わるエフェクトは、インフラに渡らず、呼んだ側に返る。「保存」が押されると、保存する場所を尋ねるエフェクトが返り、ファイルは書かれない。
#[test]
fn screen_effect_goes_back_to_the_caller() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());

    let effects = dispatcher.dispatch(&mut store, Event::SavePressed);

    assert_eq!(
        effects,
        [ScreenEffect::AskSavePath {
            default_name: "無題.zine".to_owned()
        }]
    );
    let files: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(files, ["settings.json"]);
}

// ファイルの読み書きのエフェクトは、呼んだ側に返らない。台紙のサイズを選ぶと、設定が書かれ、何も返らない。
#[test]
fn file_effect_does_not_go_back_to_the_caller() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start(dir.path());

    let effects = dispatcher.dispatch(
        &mut store,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );

    assert_eq!(effects, []);
    assert!(dir.path().join("settings.json").exists());
}

// 保存する場所が選ばれると、インフラが、その場所に保存のファイルを書く。書いたファイルを読み解くと、同じ台紙である。保存の失敗は、覚えられない。
#[test]
fn chosen_save_path_gets_the_save_file() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    drop_file(&mut store, &dispatcher, png(dir.path(), "sample.png"));
    let path = dir.path().join("sample.zine");

    let effects = dispatcher.dispatch(&mut store, Event::SavePathChosen(path.clone()));

    assert_eq!(effects, []);
    let read = read_zine(&fs::read(&path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    let sheet = store.model().sheet().unwrap();
    assert_eq!(read.size(), sheet.size());
    assert_eq!(read.objects().len(), 1);
    let image = read.objects()[0].as_image().unwrap();
    assert_eq!((image.width(), image.height()), (40, 30));
    assert!(!store.model().has_save_failed());
}

// 保存のファイルを書けなかったことは、インフラからモデルに戻る。フォルダーのない場所を選ぶと、モデルは、保存の失敗を覚える。
#[test]
fn failed_write_of_the_save_file_goes_back_to_the_model() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let path = dir.path().join("missing").join("sample.zine");

    let effects = dispatcher.dispatch(&mut store, Event::SavePathChosen(path.clone()));

    assert_eq!(effects, []);
    assert!(!path.exists());
    assert!(store.model().has_save_failed());
}

// 保存のダイアログが取り消されても、ファイルは書かれず、何も返らない。
#[test]
fn cancelled_save_writes_no_file() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());

    let effects = dispatcher.dispatch(&mut store, Event::SaveCancelled);

    assert_eq!(effects, []);
    let files: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(files, ["settings.json"]);
}
