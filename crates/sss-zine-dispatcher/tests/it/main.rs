//! The tests of the dispatcher.

mod drawing_functions;

use std::{
    fs,
    path::{Path, PathBuf},
};

use sss_zine_core::{
    BackgroundImageChoice, Event, ExportKind, ImageSelectedEvent, Leave, ObjectGeometry, OpenFailure,
    ResizeHandle, ScreenEffect, SelectedEvent, Selection, TextSelectedEvent,
};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, RgbColor, SheetSize, read_zine};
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
        Event::SheetSizeChosen {
            size: SheetSize::new(800, 600).unwrap(),
            background: RgbColor::WHITE,
        },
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
        Event::SheetSizeChosen {
            size: SheetSize::new(800, 600).unwrap(),
            background: RgbColor::WHITE,
        },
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
        Event::SheetSizeChosen {
            size: SheetSize::new(800, 600).unwrap(),
            background: RgbColor::WHITE,
        },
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
    assert_eq!((image.width(), image.height()), (40., 30.));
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
    assert_eq!((object.x(), object.y()), (12., 34.));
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
        .dispatch(TextSelectedEvent::TextChanged("あa".to_owned()));

    let object = store.model().selected_object().unwrap();
    assert_eq!(object.as_text().unwrap().text(), "あa");
}

// 選択されているテキストへのイベントが返したファイルのエフェクトも、インフラが実行する。フォントを選ぶと、設定のファイルに書かれ、次の起動で、新しいテキストオブジェクトがそのフォントで始まる。
#[test]
fn file_effect_of_the_selected_text_is_run_by_the_infra() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    dispatcher.dispatch(&mut store, Event::AddTextPressed);

    dispatcher
        .selected_text(&mut store)
        .unwrap()
        .dispatch(TextSelectedEvent::FontFamilyChanged(Some(
            "Sample Serif".to_owned(),
        )));

    let (mut next, dispatcher) = start_with_sheet(dir.path());
    dispatcher.dispatch(&mut next, Event::AddTextPressed);
    let object = next.model().selected_object().unwrap();
    assert_eq!(
        object.as_text().unwrap().font_family(),
        Some("Sample Serif")
    );
}

// 選択されている画像へのイベントは、その画像に届く。比を保たずに右の辺のハンドルを動かすと、画像の幅だけが変わる。画像は40px×30pxで、台紙の中央に置かれる。
#[test]
fn event_for_the_selected_image_reaches_it() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    drop_file(&mut store, &dispatcher, png(dir.path(), "sample.png"));
    let fixed = store
        .model()
        .selected_object()
        .unwrap()
        .fixed_point(ResizeHandle::Right);

    dispatcher
        .selected_image(&mut store)
        .unwrap()
        .dispatch(ImageSelectedEvent::ResizedFreely {
            handle: ResizeHandle::Right,
            x: 500.,
            y: 0.,
            fixed,
        });

    let object = store.model().selected_object().unwrap();
    assert_eq!(
        (object.x(), object.width(), object.height()),
        (380., 120., 30.)
    );
}

// テキストオブジェクトが選択されているときと、何も選択されていないときは、選択されている画像への道は開かない。
#[test]
fn no_way_to_an_image_opens_unless_an_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    assert!(dispatcher.selected_image(&mut store).is_none());

    dispatcher.dispatch(&mut store, Event::AddTextPressed);

    assert!(dispatcher.selected_image(&mut store).is_none());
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

    assert_eq!(effects, [ScreenEffect::AskSavePath { default_name: None }]);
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
        Event::SheetSizeChosen {
            size: SheetSize::new(800, 600).unwrap(),
            background: RgbColor::WHITE,
        },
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

    let effects =
        dispatch_drawing_no_thumbnail(&mut store, &dispatcher, Event::SavePathChosen(path.clone()));

    assert_eq!(effects, []);
    let read = read_zine(&fs::read(&path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    let sheet = store.model().sheet().unwrap();
    assert_eq!(read.size(), sheet.size());
    assert_eq!(read.objects().len(), 1);
    let image = read.objects()[0].as_image().unwrap();
    assert_eq!((image.width(), image.height()), (40., 30.));
    assert!(!store.model().has_save_failed());
}

// 保存のファイルを書けなかったことは、インフラからモデルに戻る。フォルダーのない場所を選ぶと、モデルは、保存の失敗を覚える。
#[test]
fn failed_write_of_the_save_file_goes_back_to_the_model() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let path = dir.path().join("missing").join("sample.zine");

    let effects =
        dispatch_drawing_no_thumbnail(&mut store, &dispatcher, Event::SavePathChosen(path.clone()));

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

// 書き出しの種類が選ばれると、書き出す場所を尋ねるエフェクトが、呼んだ側に返る。場所が選ばれると、台紙をPNGに描くエフェクトが、呼んだ側に返る。どちらでも、ファイルは書かれない。
#[test]
fn export_effects_of_the_screen_go_back_to_the_caller() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let path = dir.path().join("sample.png");

    let kind = ExportKind::Png;
    let asked = dispatcher.dispatch(&mut store, Event::ExportPressed(kind));
    let drawn = dispatcher.dispatch(
        &mut store,
        Event::ExportPathChosen {
            kind,
            path: path.clone(),
        },
    );

    assert_eq!(
        asked,
        [ScreenEffect::AskExportPath {
            kind,
            default_name: None
        }]
    );
    let sheet = store.model().sheet().unwrap().clone();
    assert_eq!(drawn, [ScreenEffect::DrawSheetPng { sheet, path }]);
    assert_eq!(file_names(dir.path()), ["settings.json"]);
}

// 台紙を描いたPNGが届くと、インフラが、その場所にPNGのファイルを書く。書き出しの失敗は、覚えられない。
#[test]
fn drawn_png_is_written_by_the_infra() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let path = dir.path().join("sample.png");

    let effects = dispatcher.dispatch(
        &mut store,
        Event::ExportDrawn {
            path: path.clone(),
            bytes: Some(vec![1, 2, 3]),
        },
    );

    assert_eq!(effects, []);
    assert_eq!(fs::read(&path).unwrap(), [1, 2, 3]);
    assert!(!store.model().has_export_failed());
}

// PNGのファイルを書けなかったことは、インフラからモデルに戻る。フォルダーのない場所では、モデルは、書き出しの失敗を覚える。
#[test]
fn failed_write_of_the_png_file_goes_back_to_the_model() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let path = dir.path().join("missing").join("sample.png");

    let effects = dispatcher.dispatch(
        &mut store,
        Event::ExportDrawn {
            path: path.clone(),
            bytes: Some(vec![1, 2, 3]),
        },
    );

    assert_eq!(effects, []);
    assert!(!path.exists());
    assert!(store.model().has_export_failed());
}

// 書き出しのダイアログが取り消されても、ファイルは書かれず、何も返らない。
#[test]
fn cancelled_export_writes_no_file() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());

    let effects = dispatcher.dispatch(&mut store, Event::ExportCancelled);

    assert_eq!(effects, []);
    assert_eq!(file_names(dir.path()), ["settings.json"]);
}

fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn dispatch_drawing_no_thumbnail(
    store: &mut Store,
    dispatcher: &Dispatcher,
    event: Event,
) -> Vec<ScreenEffect> {
    let mut effects = dispatcher.dispatch(store, event);
    while let Some(index) = effects
        .iter()
        .position(|effect| matches!(effect, ScreenEffect::DrawThumbnail { .. }))
    {
        let ScreenEffect::DrawThumbnail { path, .. } = effects.remove(index) else {
            unreachable!();
        };
        effects.extend(dispatcher.dispatch(store, Event::ThumbnailDrawn { path, png: None }));
    }
    effects
}

fn saved_file(dir: &Path) -> PathBuf {
    let settings = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(settings.path());
    drop_file(&mut store, &dispatcher, png(dir, "sample.png"));
    let path = dir.join("sample.zine");
    dispatch_drawing_no_thumbnail(&mut store, &dispatcher, Event::SavePathChosen(path.clone()));
    path
}

// 「開く」が押されると、開くファイルを尋ねるエフェクトが、呼んだ側に返る。台紙が作られる前でも返る。
#[test]
fn pressing_open_gives_the_caller_the_effect_that_asks_which_file_to_open() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start(dir.path());

    let effects = dispatcher.dispatch(&mut store, Event::OpenPressed);

    assert_eq!(effects, [ScreenEffect::AskOpenPath]);
    assert!(store.model().sheet().is_none());
}

// 開くファイルが選ばれると、インフラがそのファイルを読み、中身がモデルに戻って、台紙になる。台紙が作られる前でも開ける。台紙は、保存したときのサイズで、保存した画像がある。
#[test]
fn chosen_file_is_read_by_the_infra_and_becomes_the_sheet() {
    let dir = TempDir::new().unwrap();
    let path = saved_file(dir.path());
    let settings = TempDir::new().unwrap();
    let (mut store, dispatcher) = start(settings.path());

    let effects = dispatcher.dispatch(&mut store, Event::OpenPathChosen(path));

    assert_eq!(effects, []);
    let sheet = store.model().sheet().unwrap();
    assert_eq!((sheet.size().width(), sheet.size().height()), (800, 600));
    assert_eq!(sheet.objects().len(), 1);
    let image = sheet.objects()[0].as_image().unwrap();
    assert_eq!((image.width(), image.height()), (40., 30.));
    assert_eq!(image.file_name(), "sample.png");
    assert_eq!(store.model().selection(), Selection::NoSelection);
    assert_eq!(store.model().open_failure(), None);
}

// 開いた台紙は、前の台紙と置き換わる。前の台紙のオブジェクトは残らない。
#[test]
fn opened_sheet_takes_the_place_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let path = saved_file(dir.path());
    let settings = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(settings.path());
    dispatcher.dispatch(&mut store, Event::AddTextPressed);
    dispatcher.dispatch(&mut store, Event::AddTextPressed);

    dispatcher.dispatch(&mut store, Event::OpenPathChosen(path));

    let objects = store.model().sheet().unwrap().objects();
    assert_eq!(objects.len(), 1);
    assert!(objects[0].as_image().is_some());
    assert_eq!(store.model().selection(), Selection::NoSelection);
}

// 読めないファイルが選ばれると、読めなかったことが、インフラからモデルに戻る。モデルは、開けなかったことを覚え、台紙は変わらない。
#[test]
fn file_that_cannot_be_read_goes_back_to_the_model_as_a_failure() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    dispatcher.dispatch(&mut store, Event::AddTextPressed);
    let path = dir.path().join("missing.zine");

    let effects = dispatcher.dispatch(&mut store, Event::OpenPathChosen(path));

    assert_eq!(effects, []);
    assert_eq!(store.model().open_failure(), Some(OpenFailure::Unreadable));
    assert_eq!(store.model().sheet().unwrap().objects().len(), 1);
}

// 保存のファイルでないファイルが選ばれると、モデルは、開けなかったことを覚える。台紙が作られる前は、台紙がないままである。
#[test]
fn file_that_is_not_a_save_file_is_not_opened() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start(dir.path());
    let path = png(dir.path(), "sample.png");

    dispatcher.dispatch(&mut store, Event::OpenPathChosen(path));

    assert_eq!(store.model().open_failure(), Some(OpenFailure::Unreadable));
    assert!(store.model().sheet().is_none());
}

// 起動のときにファイルを渡して始めると、そのファイルが、変更の印のない台紙になり、上書き保存の先はそのファイルである。
#[test]
fn starting_with_a_file_opens_it_as_an_unchanged_sheet_saved_to_that_file() {
    let dir = TempDir::new().unwrap();
    let path = saved_file(dir.path());
    let settings = TempDir::new().unwrap();

    let store = Dispatcher::new(Infra::new(settings.path())).start_with(Some(path.clone()));

    let sheet = store.model().sheet().unwrap();
    assert_eq!((sheet.size().width(), sheet.size().height()), (800, 600));
    assert_eq!(sheet.objects().len(), 1);
    assert_eq!(store.model().file_path(), Some(path.as_path()));
    assert!(!store.model().has_unsaved_changes());
    assert_eq!(store.model().open_failure(), None);
}

// 機械のフォントを渡して始めると、起動のときに渡したファイルの、機械にないフォントの名前を、モデルが持つ。
#[test]
fn starting_with_a_file_tells_its_fonts_that_the_machine_does_not_have() {
    let dir = TempDir::new().unwrap();
    let settings = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(settings.path());
    dispatcher.dispatch(&mut store, Event::AddTextPressed);
    dispatcher
        .selected_text(&mut store)
        .unwrap()
        .dispatch(TextSelectedEvent::FontFamilyChanged(Some(
            "No Such Font Sample".to_owned(),
        )));
    let path = dir.path().join("sample.zine");
    dispatch_drawing_no_thumbnail(&mut store, &dispatcher, Event::SavePathChosen(path.clone()));

    let store = Dispatcher::new(Infra::new(settings.path()))
        .with_font_families(vec!["Sample Sans".to_owned()])
        .start_with(Some(path));

    assert_eq!(store.model().missing_fonts(), ["No Such Font Sample"]);
}

// 起動のときに開けないファイルを渡して始めると、台紙はなく、モデルは開けなかったことを覚えている。
#[test]
fn starting_with_a_file_that_cannot_be_opened_leaves_no_sheet() {
    let dir = TempDir::new().unwrap();

    let store =
        Dispatcher::new(Infra::new(dir.path())).start_with(Some(dir.path().join("missing.zine")));

    assert!(store.model().sheet().is_none());
    assert_eq!(store.model().open_failure(), Some(OpenFailure::Unreadable));
}

// 起動のときにファイルがなければ、台紙はなく、開けなかったことも覚えていない。
#[test]
fn starting_without_a_file_leaves_no_sheet_and_no_failure() {
    let dir = TempDir::new().unwrap();

    let store = Dispatcher::new(Infra::new(dir.path())).start_with(None);

    assert!(store.model().sheet().is_none());
    assert_eq!(store.model().open_failure(), None);
}

// 開くダイアログが取り消されても、何も返らず、台紙は変わらない。
#[test]
fn cancelled_open_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start(dir.path());

    let effects = dispatcher.dispatch(&mut store, Event::OpenCancelled);

    assert_eq!(effects, []);
    assert!(store.model().sheet().is_none());
    assert_eq!(store.model().open_failure(), None);
}

// 「選択」が押されると、背景画像のファイルを尋ねるエフェクトが、呼んだ側に返る。
#[test]
fn pressing_select_gives_the_caller_the_effect_that_asks_for_the_background_image() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());

    let effects = dispatcher.dispatch(&mut store, Event::BackgroundImagePressed);

    assert_eq!(effects, [ScreenEffect::AskBackgroundImagePath]);
}

// 背景画像のファイルが選ばれると、インフラがそのファイルを読み、中身がモデルに戻って、置き方の選びを待つ。
#[test]
fn chosen_background_image_is_read_by_the_infra_and_waits_for_the_choice() {
    let dir = TempDir::new().unwrap();
    let path = png(dir.path(), "sample.png");
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    dispatcher.dispatch(&mut store, Event::BackgroundImagePressed);

    let effects = dispatcher.dispatch(&mut store, Event::BackgroundImagePathChosen(path));

    assert_eq!(effects, []);
    let pending = store.model().pending_background_image().unwrap();
    assert_eq!((pending.pixel_width(), pending.pixel_height()), (40, 30));
    assert!(store.model().sheet().unwrap().background_image().is_none());
}

// 台紙のサイズを画像に合わせると、設定のファイルに前回のサイズが書かれる。
#[test]
fn sheet_to_image_writes_the_settings_file() {
    let dir = TempDir::new().unwrap();
    let path = png(dir.path(), "sample.png");
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    dispatcher.dispatch(&mut store, Event::BackgroundImagePressed);
    dispatcher.dispatch(&mut store, Event::BackgroundImagePathChosen(path));

    dispatcher.dispatch(
        &mut store,
        Event::BackgroundImagePlaced(BackgroundImageChoice::SheetToImage),
    );

    let (next, _) = start(dir.path());
    assert_eq!(
        next.model().last_sheet_size(),
        SheetSize::new(40, 30).unwrap()
    );
}

// 保存していない変更があるときに終了を頼み、確かめるダイアログで「保存」を押すと、インフラが開いているファイルを書き、その結果がモデルに戻って、終了のエフェクトが呼んだ側に返る。
#[test]
fn saving_before_quitting_writes_the_file_and_returns_the_exit() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let path = dir.path().join("sample.zine");
    dispatch_drawing_no_thumbnail(&mut store, &dispatcher, Event::SavePathChosen(path.clone()));
    dispatcher.dispatch(&mut store, Event::AddTextPressed);
    assert_eq!(
        dispatcher.dispatch(&mut store, Event::LeaveRequested(Leave::Quit)),
        []
    );
    assert_eq!(store.model().confirming_leave(), Some(Leave::Quit));

    let effects = dispatch_drawing_no_thumbnail(&mut store, &dispatcher, Event::LeaveSavePressed);

    assert_eq!(effects, [ScreenEffect::Exit]);
    let read = read_zine(&fs::read(&path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    assert_eq!(read.objects().len(), 1);
    assert!(!store.model().has_unsaved_changes());
}

// 保存に失敗したときは、終了のエフェクトは返らず、台紙は残る。開いているファイルのフォルダーを消して確かめる。
#[test]
fn failed_save_before_quitting_returns_no_exit() {
    let dir = TempDir::new().unwrap();
    let (mut store, dispatcher) = start_with_sheet(dir.path());
    let folder = dir.path().join("folder");
    fs::create_dir(&folder).unwrap();
    dispatch_drawing_no_thumbnail(
        &mut store,
        &dispatcher,
        Event::SavePathChosen(folder.join("sample.zine")),
    );
    fs::remove_dir_all(&folder).ok();
    dispatcher.dispatch(&mut store, Event::AddTextPressed);
    dispatcher.dispatch(&mut store, Event::LeaveRequested(Leave::Quit));

    let effects = dispatch_drawing_no_thumbnail(&mut store, &dispatcher, Event::LeaveSavePressed);

    assert_eq!(effects, []);
    assert!(store.model().sheet().is_some());
    assert!(store.model().has_save_failed());
}

// OSの言語を渡して起動すると、コアは、その言語で始まる。設定に言語がないときである。
#[test]
fn os_language_reaches_the_model_at_the_start() {
    let dir = TempDir::new().unwrap();

    let store = Dispatcher::new(Infra::new(dir.path()))
        .with_os_language(Some("ja-JP".to_owned()))
        .start();

    assert_eq!(store.model().language(), sss_zine_core::Language::Japanese);
}
