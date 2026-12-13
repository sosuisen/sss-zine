use std::{collections::HashSet, path::PathBuf};

use sss_zine_core::{
    Effect, Event, FileEffect, MAX_SAVE_FILE_SIZE, Model, Object, ObjectId, OpenFailure,
    ReadZineError, ScreenEffect, Selection, SheetSize, TextSelectedEvent, read_zine,
};

use super::images::{drop_at, model_with_sheet, png};
use super::reading::{file_with_png_declaring, zip_of};
use super::saving::{
    Saved, model_with_image_and_selected_text, model_with_image_text_image,
    model_with_selected_empty_text, models_in_every_selection_state, operations_of_the_artist,
    operations_that_do_nothing, saved, saved_values, type_text, written,
};

fn models_before_and_after_the_sheet_is_made() -> Vec<Model> {
    let mut models = vec![Model::new(None)];
    models.extend(models_in_every_selection_state());
    models
}

fn source_model() -> Model {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(640, 480).unwrap()));
    drop_at(&mut model, &png("first.png", 20, 10), 100., 200.);
    model.handle(Event::AddTextPressed);
    type_text(&mut model, "こんにちは\nsample");
    model
}

fn source_file() -> Vec<u8> {
    saved(&mut source_model())
}

fn source_values() -> Vec<Saved> {
    saved_values(source_model().sheet().unwrap())
}

fn newer_file() -> Vec<u8> {
    zip_of(&[("manifest.json", br#"{"version": 2}"#.to_vec())])
}

fn read(model: &mut Model, bytes: Option<Vec<u8>>) -> Vec<Effect> {
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes,
    })
}

fn ids(model: &Model) -> Vec<ObjectId> {
    let objects = model.sheet().unwrap().objects();
    objects.iter().map(Object::id).collect()
}

// 「開く」が押されると、モデルは、開くファイルを尋ねるエフェクトを返す。台紙が作られる前でも、選択なし、画像を選択中、テキストを選択中のどの状態でも同じで、台紙も選択も変わらない。
#[test]
fn pressing_open_returns_the_effect_that_asks_which_file_to_open() {
    for mut model in models_before_and_after_the_sheet_is_made() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::OpenPressed);

        assert_eq!(
            effects,
            [Effect::Screen(ScreenEffect::AskOpenPath)],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// 開くファイルが選ばれると、モデルは、そのファイルを読むエフェクトを返す。エフェクトは、読んでよいファイルの大きさの上限として、512MBを持つ。パスは、拡張子が`.zine`でなくても、そのままである。台紙が作られる前でも、どの選択の状態でも同じで、台紙も選択も変わらない。
#[test]
fn choosing_the_file_returns_the_effect_that_reads_it_within_512_mb() {
    for mut model in models_before_and_after_the_sheet_is_made() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();
        let path = PathBuf::from("folder/sample.txt");

        let effects = model.handle(Event::OpenPathChosen(path.clone()));

        assert_eq!(
            effects,
            [Effect::File(FileEffect::ReadSaveFile {
                path,
                max_size: 512 * 1024 * 1024,
            })],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// 開くダイアログが取り消されても、台紙も、選択も、保存の失敗の印も、開けなかった印も変わらず、エフェクトも返らない。台紙が作られる前でも、どの選択の状態でも同じである。
#[test]
fn cancelling_the_open_dialog_changes_nothing() {
    for mut model in models_before_and_after_the_sheet_is_made() {
        if model.sheet().is_some() {
            written(&mut model, false);
        }
        read(&mut model, None);
        let sheet = model.sheet().cloned();
        let selection = model.selection();
        let has_save_failed = model.has_save_failed();

        let effects = model.handle(Event::OpenCancelled);

        assert_eq!(effects, [], "{selection:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
        assert_eq!(model.has_save_failed(), has_save_failed);
        assert_eq!(model.open_failure(), Some(OpenFailure::Unreadable));
    }
}

// 保存のファイルの中身が届くと、台紙は、ファイルの台紙に置き換わる。サイズ、オブジェクトの値、重ね順は、保存したときと同じである。前の台紙のオブジェクトは残らない。選択は「選択なし」になり、エフェクトは返らない。台紙が作られる前でも、どの選択の状態でも同じである。
#[test]
fn read_save_file_replaces_the_sheet_and_clears_the_selection() {
    for mut model in models_before_and_after_the_sheet_is_made() {
        let before = model.selection();

        let effects = read(&mut model, Some(source_file()));

        assert_eq!(effects, [], "{before:?}");
        let sheet = model.sheet().unwrap();
        assert_eq!((sheet.size().width(), sheet.size().height()), (640, 480));
        assert_eq!(saved_values(sheet), source_values(), "{before:?}");
        assert_eq!(model.selection(), Selection::NoSelection, "{before:?}");
        assert!(model.selected_object().is_none());
        assert_eq!(model.open_failure(), None);
    }
}

// 変換中の文字は、ファイルを開くと捨てられる。
#[test]
fn composing_characters_are_thrown_away_when_a_file_is_opened() {
    let mut model = model_with_selected_empty_text();
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CompositionChanged("あ".to_owned()));

    read(&mut model, Some(source_file()));

    assert_eq!(model.composition(), "");
}

// 開いた台紙のオブジェクトのIDは、前の台紙のどのオブジェクトのIDとも違い、互いにも違う。同じファイルをもう一度開いても、開いた後にオブジェクトを追加しても、IDは、それまでのどれとも違う。
#[test]
fn opened_objects_get_identities_that_were_never_used() {
    let mut model = model_with_image_text_image();
    let mut all = ids(&model);

    read(&mut model, Some(source_file()));
    all.extend(ids(&model));
    model.handle(Event::AddTextPressed);
    all.push(*ids(&model).last().unwrap());
    read(&mut model, Some(source_file()));
    all.extend(ids(&model));
    drop_at(&mut model, &png("second.png", 20, 10), 100., 200.);
    all.push(*ids(&model).last().unwrap());

    assert_eq!(all.len(), 3 + 2 + 1 + 2 + 1);
    let unique: HashSet<ObjectId> = all.iter().copied().collect();
    assert_eq!(unique.len(), all.len(), "{all:?}");
}

// 台紙が作られる前にファイルを開いたときも、開いた後に追加したオブジェクトのIDは、開いたオブジェクトのどのIDとも違う。
#[test]
fn object_added_after_the_first_open_gets_a_new_identity() {
    let mut model = Model::new(None);
    read(&mut model, Some(source_file()));

    model.handle(Event::AddTextPressed);

    let all = ids(&model);
    let unique: HashSet<ObjectId> = all.iter().copied().collect();
    assert_eq!(all.len(), 3);
    assert_eq!(unique.len(), 3, "{all:?}");
    assert_eq!(model.selection(), Selection::TextSelected(all[2]));
}

// 開いた台紙は、開く前からの表示領域の大きさに合わせた倍率で表示される。
#[test]
fn opened_sheet_is_scaled_to_the_view_that_was_there() {
    let mut model = model_with_sheet();
    model.handle(Event::ViewResized {
        width: 352.,
        height: 272.,
    });

    read(&mut model, Some(source_file()));

    assert_eq!(model.view_size(), Some((352., 272.)));
    assert_eq!(model.scale(), Some(0.5));
}

// 開いたファイルの名前は、覚えない。開いた後で「保存」を押すと、既定のファイル名は「無題.zine」である。
#[test]
fn name_of_the_opened_file_is_not_remembered() {
    let mut model = Model::new(None);
    read(&mut model, Some(source_file()));

    let effects = model.handle(Event::SavePressed);

    assert_eq!(
        effects,
        [Effect::Screen(ScreenEffect::AskSavePath {
            default_name: "無題.zine".to_owned()
        })]
    );
}

// ファイルを開いても、前回作った台紙のサイズは変わらない。
#[test]
fn opening_a_file_does_not_change_the_last_sheet_size() {
    let mut model = Model::new(None);

    read(&mut model, Some(source_file()));

    assert_eq!(model.last_sheet_size(), SheetSize::default());
}

// 開いた台紙を保存すると、開いたファイルと同じ中身になる。
#[test]
fn opened_sheet_is_saved_with_the_same_bytes() {
    let mut model = Model::new(None);
    read(&mut model, Some(source_file()));

    assert_eq!(saved(&mut model), source_file());
}

// ファイルを読めなかったときと、中身が保存のファイルでないときは、モデルは、開けなかったことを覚える。新しい版のファイルのときは、新しい版であることを覚える。台紙も選択も変わらず、エフェクトも返らない。台紙が作られる前でも、どの選択の状態でも同じである。起動した直後と、台紙を作った直後は、何も覚えていない。
#[test]
fn file_that_cannot_be_opened_is_kept_as_a_failure_and_changes_nothing() {
    let cases = [
        (None, OpenFailure::Unreadable),
        (Some(b"sample".to_vec()), OpenFailure::Unreadable),
        (Some(newer_file()), OpenFailure::NewerVersion),
    ];
    for (bytes, failure) in cases {
        for mut model in models_before_and_after_the_sheet_is_made() {
            let sheet = model.sheet().cloned();
            let selection = model.selection();
            assert_eq!(model.open_failure(), None);

            let effects = read(&mut model, bytes.clone());

            assert_eq!(effects, [], "{failure:?} {selection:?}");
            assert_eq!(model.open_failure(), Some(failure), "{selection:?}");
            assert_eq!(model.sheet().cloned(), sheet);
            assert_eq!(model.selection(), selection);
        }
    }
}

// 中身が上限の512MBを超える保存のファイルが届いたときも、モデルは、開けなかったことを覚える。台紙も選択も変わらず、エフェクトも返らない。PNGの見出しが16384px×16384pxと書いているファイルで確かめる。このファイルは、読み解くと、大きすぎるという誤りになる。
#[test]
fn file_with_contents_over_the_limit_is_kept_as_a_failure_and_changes_nothing() {
    let file = file_with_png_declaring(16384, 16384);
    assert_eq!(
        read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
        ReadZineError::TooLarge
    );
    for mut model in models_before_and_after_the_sheet_is_made() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = read(&mut model, Some(file.clone()));

        assert_eq!(effects, [], "{selection:?}");
        assert_eq!(model.open_failure(), Some(OpenFailure::Unreadable));
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// 開けなかった後で、もう一度開けなかったときは、モデルは、後の方の理由を覚える。
#[test]
fn second_failed_open_replaces_the_first() {
    let mut model = model_with_sheet();
    read(&mut model, Some(newer_file()));

    read(&mut model, None);

    assert_eq!(model.open_failure(), Some(OpenFailure::Unreadable));
}

// 開けなかったことは、描き手の次の操作で消える。操作は、保存の失敗が消える操作と同じである。
#[test]
fn failed_open_is_forgotten_at_the_next_operation_of_the_artist() {
    for (name, operate) in operations_of_the_artist() {
        let mut model = model_with_image_and_selected_text();
        read(&mut model, None);

        operate(&mut model);

        assert_eq!(model.open_failure(), None, "{name}");
    }
}

// 開けなかったことは、何もしないと決めた操作では消えない。操作は、保存の失敗が消えない操作と同じである。表示領域の大きさが変わっても、画像でないファイルを1つドロップしても、消えない。
#[test]
fn failed_open_stays_at_an_operation_that_does_nothing() {
    for (name, start, operate) in operations_that_do_nothing() {
        let mut model = start();
        read(&mut model, Some(newer_file()));

        operate(&mut model);

        assert_eq!(
            model.open_failure(),
            Some(OpenFailure::NewerVersion),
            "{name}"
        );
    }

    let mut model = model_with_sheet();
    read(&mut model, Some(newer_file()));
    model.handle(Event::ViewResized {
        width: 800.,
        height: 600.,
    });
    model.handle(Event::FileRead {
        path: PathBuf::from("sample.txt"),
        at: None,
        bytes: Some(b"sample".to_vec()),
    });
    assert_eq!(model.open_failure(), Some(OpenFailure::NewerVersion));
}

// 台紙が作られる前に開けなかったことは、台紙を作ると消える。「開く」をもう一度押しても消える。
#[test]
fn failed_open_before_the_sheet_is_forgotten_when_the_sheet_is_made_or_open_is_pressed() {
    let mut model = Model::new(None);
    read(&mut model, None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(640, 480).unwrap()));
    assert_eq!(model.open_failure(), None);

    let mut model = Model::new(None);
    read(&mut model, None);
    model.handle(Event::OpenPressed);
    assert_eq!(model.open_failure(), None);
}

// ファイルを開けたときは、保存の失敗も、前に開けなかったことも消える。開けなかったときは、保存の失敗は消えない。
#[test]
fn opening_a_file_forgets_the_failures() {
    let mut model = model_with_sheet();
    written(&mut model, false);
    read(&mut model, None);
    assert!(model.has_save_failed());
    assert_eq!(model.open_failure(), Some(OpenFailure::Unreadable));

    read(&mut model, Some(source_file()));

    assert!(!model.has_save_failed());
    assert_eq!(model.open_failure(), None);
}
