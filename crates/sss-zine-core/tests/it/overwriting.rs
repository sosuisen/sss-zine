use std::path::{Path, PathBuf};

use sss_zine_core::{
    Effect, Event, ExportKind, FileEffect, Model, ObjectGeometry, ResizeHandle, ScreenEffect,
    SelectedEvent, TextSelectedEvent,
};
use sss_zine_document::{FontSize, RgbColor, SheetSize};

use super::images::{drop_at, model_with_sheet, png};
use super::saving::{
    model_with_image_and_selected_text, model_with_selected_empty_text, save_to, saved, type_text,
};

pub(super) fn saved_as(model: &mut Model, path: &str) {
    let (path, _) = save_to(model, path);
    model.handle(Event::SaveFileWritten {
        path,
        succeeded: true,
    });
}

pub(super) fn saved_model() -> Model {
    let mut model = model_with_image_and_selected_text();
    saved_as(&mut model, "sample.zine");
    model
}

fn opened_model(path: &str) -> Model {
    let bytes = saved(&mut model_with_image_and_selected_text());
    let mut model = model_with_sheet();
    model.handle(Event::SaveFileRead {
        path: PathBuf::from(path),
        bytes: Some(bytes),
    });
    model
}

fn to_text(model: &mut Model, event: TextSelectedEvent) {
    model.selected_text_mut().unwrap().handle(event);
}

fn object_ids(model: &Model) -> Vec<sss_zine_document::ObjectId> {
    let objects = model.sheet().unwrap().objects();
    objects.iter().map(sss_zine_document::Object::id).collect()
}

type Operation = fn(&mut Model);

fn changes_of_the_sheet() -> Vec<(&'static str, Operation)> {
    vec![
        ("sheet size", |model| {
            model.handle(Event::SheetSizeChanged(SheetSize::new(300, 200).unwrap()));
        }),
        ("background color", |model| {
            model.handle(Event::BackgroundColorChosen(RgbColor::new(0, 0, 128)));
        }),
        ("add text", |model| {
            model.handle(Event::AddTextPressed);
        }),
        ("drop one image", |model| {
            drop_at(model, &png("second.png", 20, 10), 500., 400.);
        }),
        ("reorder", |model| {
            let ids = object_ids(model);
            model.handle(Event::ObjectReordered {
                id: ids[0],
                to: ids[1],
            });
        }),
        ("delete", |model| {
            let ids = object_ids(model);
            model.handle(Event::ObjectDeleted(ids[0]));
        }),
        ("drag", |model| {
            model
                .selected_mut()
                .unwrap()
                .handle(SelectedEvent::Dragged { x: 1., y: 2. });
        }),
        ("resize", |model| {
            let fixed = model
                .selected_object()
                .unwrap()
                .fixed_point(ResizeHandle::Right);
            to_text(
                model,
                TextSelectedEvent::Resized {
                    handle: ResizeHandle::Right,
                    x: 900.,
                    y: 0.,
                    fixed,
                },
            );
        }),
        ("font size", |model| {
            to_text(
                model,
                TextSelectedEvent::FontSizeChanged(FontSize::parse("48").unwrap()),
            );
        }),
        ("font family", |model| {
            to_text(
                model,
                TextSelectedEvent::FontFamilyChanged(Some("Sample Serif".to_owned())),
            );
        }),
        ("change the text", |model| {
            to_text(model, TextSelectedEvent::TextChanged("a".to_owned()));
        }),
    ]
}

fn operations_that_keep_the_sheet() -> Vec<(&'static str, Operation)> {
    vec![
        ("open", |model| {
            model.handle(Event::OpenPressed);
        }),
        ("cancel open", |model| {
            model.handle(Event::OpenCancelled);
        }),
        ("export", |model| {
            model.handle(Event::ExportPressed(ExportKind::Png));
        }),
        ("cancel save", |model| {
            model.handle(Event::SaveCancelled);
        }),
        ("click another object", |model| {
            let ids = object_ids(model);
            model.handle(Event::ObjectClicked(ids[0]));
        }),
        ("deselect", |model| {
            model
                .selected_mut()
                .unwrap()
                .handle(SelectedEvent::DeselectPressed);
        }),
        ("reorder to the same place", |model| {
            let ids = object_ids(model);
            model.handle(Event::ObjectReordered {
                id: ids[0],
                to: ids[0],
            });
        }),
        ("same text", |model| {
            to_text(model, TextSelectedEvent::TextChanged("sample".to_owned()));
        }),
        ("current font", |model| {
            to_text(model, TextSelectedEvent::FontFamilyChanged(None));
        }),
        ("same sheet size", |model| {
            let size = model.sheet().unwrap().size();
            model.handle(Event::SheetSizeChanged(size));
        }),
        ("same background color", |model| {
            let color = model.sheet().unwrap().background();
            model.handle(Event::BackgroundColorChosen(color));
        }),
        ("view resized", |model| {
            model.handle(Event::ViewResized {
                width: 800.,
                height: 600.,
            });
        }),
    ]
}

// 台紙を作る前は、保存していない変更はなく、開いているファイルもない。
#[test]
fn model_before_the_sheet_has_no_unsaved_changes_and_no_file() {
    let model = Model::new(None);

    assert!(!model.has_unsaved_changes());
    assert_eq!(model.file_path(), None);
}

// 台紙を作った直後は、保存していない変更がある。まだファイルがないためである。開いているファイルはない。
#[test]
fn new_sheet_has_unsaved_changes_and_no_file() {
    let model = model_with_sheet();

    assert!(model.has_unsaved_changes());
    assert_eq!(model.file_path(), None);
}

// 保存のファイルを書けたことが届くと、そのファイルが開いているファイルになり、保存していない変更はなくなる。
#[test]
fn successful_save_keeps_the_file_and_clears_the_unsaved_changes() {
    let mut model = model_with_image_and_selected_text();

    saved_as(&mut model, "sample");

    assert_eq!(model.file_path(), Some(Path::new("sample.zine")));
    assert!(!model.has_unsaved_changes());
}

// 保存のファイルを書けなかったときは、保存していない変更は残り、開いているファイルも変わらない。
#[test]
fn failed_save_keeps_the_unsaved_changes_and_the_file() {
    let mut model = saved_model();
    type_text(&mut model, "a");
    let (path, _) = save_to(&mut model, "other.zine");

    model.handle(Event::SaveFileWritten {
        path,
        succeeded: false,
    });

    assert!(model.has_unsaved_changes());
    assert_eq!(model.file_path(), Some(Path::new("sample.zine")));
    assert!(model.has_save_failed());
}

// 保存した後に台紙やオブジェクトを変えると、保存していない変更ができる。
#[test]
fn change_of_the_sheet_after_a_save_makes_unsaved_changes() {
    for (name, operate) in changes_of_the_sheet() {
        let mut model = saved_model();

        operate(&mut model);

        assert!(model.has_unsaved_changes(), "{name}");
    }
}

// 台紙もオブジェクトも変えない操作では、保存していない変更はできない。同じ文字、同じ台紙のサイズ、同じ背景色、今のフォント、元と同じ位置への並べ替えも、変更ではない。
#[test]
fn operation_that_keeps_the_sheet_makes_no_unsaved_changes() {
    for (name, operate) in operations_that_keep_the_sheet() {
        let mut model = saved_model();

        operate(&mut model);

        assert!(!model.has_unsaved_changes(), "{name}");
    }
}

// 開いているファイルがあるときに「保存」が押されると、モデルは、ダイアログを出さずに、そのファイルに今の台紙を書く。
#[test]
fn pressing_save_with_an_open_file_writes_over_it() {
    let mut model = saved_model();
    type_text(&mut model, "a");
    let bytes = saved(&mut model.clone());

    let effects = model.handle(Event::SavePressed);
    let [Effect::Screen(ScreenEffect::DrawThumbnail { path, .. })] = &effects[..] else {
        panic!("missing the effect that draws the thumbnail: {effects:?}");
    };
    let effects = model.handle(Event::ThumbnailDrawn {
        path: path.clone(),
        png: None,
    });

    assert_eq!(
        effects,
        [Effect::File(FileEffect::WriteSaveFile {
            path: PathBuf::from("sample.zine"),
            bytes,
        })]
    );
}

// 上書きの保存を書けたことが届くと、保存していない変更はなくなる。
#[test]
fn successful_write_over_the_open_file_clears_the_unsaved_changes() {
    let mut model = saved_model();
    type_text(&mut model, "a");
    model.handle(Event::SavePressed);

    model.handle(Event::SaveFileWritten {
        path: PathBuf::from("sample.zine"),
        succeeded: true,
    });

    assert!(!model.has_unsaved_changes());
}

// 開いているファイルも、ドロップした画像もないときに「保存」が押されると、モデルは、今までどおり、名前を決めずに、保存する場所を尋ねるエフェクトを返す。
#[test]
fn pressing_save_without_a_file_or_a_dropped_image_asks_where_to_save() {
    let mut model = model_with_selected_empty_text();

    let effects = model.handle(Event::SavePressed);

    assert_eq!(
        effects,
        [Effect::Screen(ScreenEffect::AskSavePath {
            default_name: None
        })]
    );
}

// 保存したファイルを開くと、そのファイルが開いているファイルになり、保存していない変更はない。
#[test]
fn opened_file_is_the_open_file_without_unsaved_changes() {
    let model = opened_model("opened.zine");

    assert_eq!(model.file_path(), Some(Path::new("opened.zine")));
    assert!(!model.has_unsaved_changes());
}

// ファイルを開けなかったときは、開いているファイルも、保存していない変更も変わらない。
#[test]
fn failed_open_keeps_the_file_and_the_unsaved_changes() {
    let mut model = saved_model();
    type_text(&mut model, "a");

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("broken.zine"),
        bytes: None,
    });

    assert_eq!(model.file_path(), Some(Path::new("sample.zine")));
    assert!(model.has_unsaved_changes());
}

// 保存の結果が、別のファイルを開いた後に届いたときは、何もしない。開いたファイルが、開いているファイルのままで、保存の失敗も覚えない。
#[test]
fn save_result_after_another_file_was_opened_is_dropped() {
    for succeeded in [true, false] {
        let mut model = model_with_image_and_selected_text();
        let (path, _) = save_to(&mut model, "first.zine");
        model.handle(Event::SaveFileRead {
            path: PathBuf::from("opened.zine"),
            bytes: Some(saved(&mut model_with_image_and_selected_text())),
        });

        let effects = model.handle(Event::SaveFileWritten { path, succeeded });

        assert_eq!(effects, [], "{succeeded}");
        assert_eq!(model.file_path(), Some(Path::new("opened.zine")));
        assert!(!model.has_unsaved_changes());
        assert!(!model.has_save_failed());
    }
}

// 書くように頼んでいないファイルの保存の結果が届いたときは、何もしない。
#[test]
fn save_result_for_a_file_that_was_not_asked_is_dropped() {
    for succeeded in [true, false] {
        let mut model = model_with_image_and_selected_text();
        save_to(&mut model, "first.zine");

        model.handle(Event::SaveFileWritten {
            path: PathBuf::from("other.zine"),
            succeeded,
        });

        assert_eq!(model.file_path(), None, "{succeeded}");
        assert!(model.has_unsaved_changes());
        assert!(!model.has_save_failed());
    }
}

// 保存のファイルを書くように頼んだ後で台紙が変わると、書けたことが届いても、保存していない変更は残る。書いたのは、変わる前の台紙だからである。
#[test]
fn change_while_the_file_is_written_stays_unsaved() {
    let mut model = model_with_image_and_selected_text();
    let (path, _) = save_to(&mut model, "sample.zine");
    type_text(&mut model, "a");

    model.handle(Event::SaveFileWritten {
        path,
        succeeded: true,
    });

    assert!(model.has_unsaved_changes());
    assert_eq!(model.file_path(), Some(Path::new("sample.zine")));
}

// 別の場所を選んで保存し、書けたときは、その場所が開いているファイルになる。
#[test]
fn save_to_another_path_makes_it_the_open_file() {
    let mut model = saved_model();
    type_text(&mut model, "a");

    saved_as(&mut model, "other.zine");

    assert_eq!(model.file_path(), Some(Path::new("other.zine")));
    assert!(!model.has_unsaved_changes());
}

// 保存していない変更がないときに「保存」が押されたイベントが届くと、panicする。そのときは、「保存」を押せないためである。
#[test]
#[should_panic(expected = "SavePressed must not arrive without unsaved changes")]
fn save_pressed_event_panics_without_unsaved_changes() {
    saved_model().handle(Event::SavePressed);
}

// 保存した後で背景色を変え、元の色に戻すと、保存していない変更はなくなる。保存した台紙と同じになるためである。
#[test]
fn change_back_to_the_saved_sheet_leaves_no_unsaved_changes() {
    let mut model = saved_model();
    let saved_color = model.sheet().unwrap().background();
    model.handle(Event::BackgroundColorChosen(RgbColor::new(0, 0, 128)));
    assert!(model.has_unsaved_changes());

    model.handle(Event::BackgroundColorChosen(saved_color));

    assert!(!model.has_unsaved_changes());
}
