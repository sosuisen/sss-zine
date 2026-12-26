use std::path::PathBuf;

use sss_zine_core::{Effect, Event, ExportKind, FileEffect, Model, ScreenEffect};
use sss_zine_document::Sheet;

use super::images::{drop_at, model_with_sheet, png};
use super::overwriting::saved_as;
use super::saving::{
    model_with_image_and_selected_text, models_in_every_selection_state, operations_of_the_artist,
    operations_that_do_nothing,
};

fn export_to(model: &mut Model, path: &str) -> (Sheet, PathBuf) {
    let mut effects = model.handle(Event::ExportPathChosen {
        kind: ExportKind::Png,
        path: PathBuf::from(path),
    });
    let Some(Effect::Screen(ScreenEffect::DrawSheetPng { sheet, path })) = effects.pop() else {
        panic!("missing the effect that draws the sheet");
    };
    assert_eq!(effects, []);
    (sheet, path)
}

fn drawn(model: &mut Model, bytes: Option<Vec<u8>>) -> Vec<Effect> {
    model.handle(Event::ExportDrawn {
        path: PathBuf::from("sample.png"),
        bytes,
    })
}

fn written(model: &mut Model, succeeded: bool) -> Vec<Effect> {
    model.handle(Event::ExportFileWritten {
        path: PathBuf::from("sample.png"),
        succeeded,
    })
}

// 書き出しの種類が選ばれると、モデルは、その種類のファイルを書き出す場所を尋ねるエフェクトを返す。選択なし、画像を選択中、テキストオブジェクトを選択中のどの状態でも同じで、台紙も選択も変わらない。既定のファイル名は、ドロップした画像のある台紙ではその画像からできた名前で、拡張子は選んだ種類のものである。ほかの台紙では決めず、画面が言語に合わせて作る。
#[test]
fn pressing_export_returns_the_effect_that_asks_where_to_export() {
    for (kind, dropped_name) in [
        (ExportKind::Png, "sample.png"),
        (ExportKind::Pdf, "sample.pdf"),
    ] {
        let names = [None, Some(dropped_name.to_owned()), None];
        for (mut model, default_name) in models_in_every_selection_state().into_iter().zip(names) {
            let sheet = model.sheet().cloned();
            let selection = model.selection();

            let effects = model.handle(Event::ExportPressed(kind));

            assert_eq!(
                effects,
                [Effect::Screen(ScreenEffect::AskExportPath {
                    kind,
                    default_name
                })],
                "{kind:?} {selection:?}"
            );
            assert_eq!(model.sheet().cloned(), sheet);
            assert_eq!(model.selection(), selection);
        }
    }
}

// 書き出す場所を尋ねるエフェクトは、保存の名前の最後の拡張子を、選んだ種類の拡張子に替えた名前を持つ。保存の名前は、開いているファイルがあるときはそのファイルの名前で、ないときはドロップした画像からできた名前である。
#[test]
fn export_is_asked_with_the_save_name_turned_into_the_chosen_kind() {
    for (kind, extension) in [(ExportKind::Png, "png"), (ExportKind::Pdf, "pdf")] {
        let mut dropped = model_with_sheet();
        drop_at(&mut dropped, &png("photo.JPG", 20, 10), 500., 400.);
        let mut saved = model_with_sheet();
        saved_as(&mut saved, "folder/archive.tar.zine");
        let mut dropped_and_saved = model_with_sheet();
        drop_at(
            &mut dropped_and_saved,
            &png("photo.JPG", 20, 10),
            500.,
            400.,
        );
        saved_as(&mut dropped_and_saved, "folder/サンプル 1.zine");

        for (mut model, name) in [
            (dropped, "photo"),
            (saved, "archive.tar"),
            (dropped_and_saved, "サンプル 1"),
        ] {
            let effects = model.handle(Event::ExportPressed(kind));

            assert_eq!(
                effects,
                [Effect::Screen(ScreenEffect::AskExportPath {
                    kind,
                    default_name: Some(format!("{name}.{extension}"))
                })]
            );
        }
    }
}

// PNGの書き出しで場所が選ばれると、モデルは、台紙をPNGに描くエフェクトを返す。エフェクトは、今の台紙と、選ばれた場所を持つ。どの選択の状態でも同じで、台紙も選択も変わらない。
#[test]
fn choosing_the_export_path_returns_the_effect_that_draws_the_sheet() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let (drawn, path) = export_to(&mut model, "sample.png");

        assert_eq!(Some(drawn), sheet, "{selection:?}");
        assert_eq!(path, PathBuf::from("sample.png"));
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// PNGの書き出しでは、選ばれた場所の拡張子が`.png`でないときは、末尾に`.png`が足される。`.png`のときは、そのままである。大文字と小文字は区別しない。拡張子が`.pdf`の場所も、PNGになる。
#[test]
fn chosen_path_without_the_png_extension_gets_it() {
    for (chosen, drawn) in [
        ("sample", "sample.png"),
        ("sample.txt", "sample.txt.png"),
        ("sample.zine", "sample.zine.png"),
        ("sample.pdf", "sample.pdf.png"),
        ("sample.PDF", "sample.PDF.png"),
        ("sample.pngx", "sample.pngx.png"),
        ("folder/sample", "folder/sample.png"),
        ("sample.png", "sample.png"),
        ("sample.PNG", "sample.PNG"),
        ("folder.png/sample", "folder.png/sample.png"),
    ] {
        let mut model = model_with_sheet();

        let (_, path) = export_to(&mut model, chosen);

        assert_eq!(path, PathBuf::from(drawn), "{chosen}");
    }
}

// PDFの書き出しで場所が選ばれると、モデルは、台紙をPDFに描くエフェクトを返す。エフェクトは、今の台紙と、選ばれた場所を持つ。どの選択の状態でも同じで、台紙も選択も変わらない。
#[test]
fn choosing_the_path_of_a_pdf_export_returns_the_effect_that_draws_a_pdf() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::ExportPathChosen {
            kind: ExportKind::Pdf,
            path: PathBuf::from("sample.pdf"),
        });

        assert_eq!(
            effects,
            [Effect::Screen(ScreenEffect::DrawSheetPdf {
                sheet: sheet.clone().expect("the model has a sheet"),
                path: PathBuf::from("sample.pdf"),
            })],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// PDFの書き出しでは、選ばれた場所の拡張子が`.pdf`でないときは、末尾に`.pdf`が足される。`.pdf`のときは、そのままである。大文字と小文字は区別しない。拡張子が`.png`の場所も、PDFになる。
#[test]
fn chosen_path_without_the_pdf_extension_gets_it() {
    for (chosen, drawn) in [
        ("sample", "sample.pdf"),
        ("sample.txt", "sample.txt.pdf"),
        ("sample.png", "sample.png.pdf"),
        ("sample.PNG", "sample.PNG.pdf"),
        ("sample.pdfx", "sample.pdfx.pdf"),
        ("folder/sample", "folder/sample.pdf"),
        ("sample.pdf", "sample.pdf"),
        ("sample.PDF", "sample.PDF"),
        ("folder/sample.Pdf", "folder/sample.Pdf"),
        ("folder.pdf/sample", "folder.pdf/sample.pdf"),
    ] {
        let mut model = model_with_sheet();

        let effects = model.handle(Event::ExportPathChosen {
            kind: ExportKind::Pdf,
            path: PathBuf::from(chosen),
        });

        let [Effect::Screen(ScreenEffect::DrawSheetPdf { path, .. })] = effects.as_slice() else {
            panic!("missing the effect that draws the PDF: {chosen}");
        };
        assert_eq!(path, &PathBuf::from(drawn), "{chosen}");
    }
}

// 書き出しのダイアログが取り消されても、台紙も選択も変わらず、エフェクトも返らない。どの選択の状態でも同じである。
#[test]
fn cancelling_the_export_dialog_changes_nothing() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::ExportCancelled);

        assert_eq!(effects, [], "{selection:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// 台紙を描いたPNGが届くと、モデルは、そのPNGを、同じ場所に書くエフェクトを返す。書き出しの失敗は覚えない。どの選択の状態でも同じで、台紙も選択も変わらない。
#[test]
fn drawn_png_returns_the_effect_that_writes_it() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = drawn(&mut model, Some(vec![1, 2, 3]));

        assert_eq!(
            effects,
            [Effect::File(FileEffect::WriteExportFile {
                path: PathBuf::from("sample.png"),
                bytes: vec![1, 2, 3],
            })],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
        assert!(!model.has_export_failed());
    }
}

// 台紙をPNGに描けなかったことが届くと、モデルは、書き出しの失敗を覚える。エフェクトは返らない。どの選択の状態でも同じである。台紙を作った直後は、失敗を覚えていない。
#[test]
fn sheet_that_could_not_be_drawn_is_kept_as_a_failed_export() {
    for mut model in models_in_every_selection_state() {
        assert!(!model.has_export_failed());

        let effects = drawn(&mut model, None);

        assert_eq!(effects, []);
        assert!(model.has_export_failed());
    }
}

// PNGのファイルを書けなかったことが届くと、モデルは、書き出しの失敗を覚える。エフェクトは返らない。保存の失敗は覚えない。どの選択の状態でも同じである。
#[test]
fn failed_write_of_the_png_file_is_kept_in_the_model() {
    for mut model in models_in_every_selection_state() {
        let effects = written(&mut model, false);

        assert_eq!(effects, []);
        assert!(model.has_export_failed());
        assert!(!model.has_save_failed());
    }
}

// PNGのファイルを書けたことが届いても、何も変わらず、エフェクトも返らない。
#[test]
fn successful_write_of_the_png_file_changes_nothing() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = written(&mut model, true);

        assert_eq!(effects, [], "{selection:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
        assert!(!model.has_export_failed());
    }
}

// 書き出しの失敗は、描き手の次の操作で消える。操作は、保存の失敗が消える操作と同じである。書き出しの種類を選んだときも消える。PNGを描けなかった失敗でも、ファイルを書けなかった失敗でも同じである。
#[test]
fn failed_export_is_forgotten_at_the_next_operation_of_the_artist() {
    for (name, operate) in operations_of_the_artist() {
        let mut model = model_with_image_and_selected_text();
        written(&mut model, false);
        operate(&mut model);
        assert!(!model.has_export_failed(), "{name}");

        let mut model = model_with_image_and_selected_text();
        drawn(&mut model, None);
        operate(&mut model);
        assert!(!model.has_export_failed(), "{name}");
    }
}

// 書き出しの失敗は、何もしないと決めた操作では消えない。書き出しのダイアログの取り消しでも消えない。
#[test]
fn failed_export_stays_at_an_operation_that_does_nothing() {
    for (name, start, operate) in operations_that_do_nothing() {
        let mut model = start();
        written(&mut model, false);

        operate(&mut model);

        assert!(model.has_export_failed(), "{name}");
    }
}

// 保存のファイルを書けなかったことが届いても、モデルは、書き出しの失敗を覚えない。
#[test]
fn failed_save_is_not_kept_as_a_failed_export() {
    let mut model = model_with_sheet();

    model.handle(Event::SaveFileWritten {
        path: PathBuf::from("sample.zine"),
        succeeded: false,
    });

    assert!(!model.has_export_failed());
}

// 台紙が作られる前に書き出しの種類が選ばれたイベントが届くと、panicする。
#[test]
#[should_panic]
fn export_pressed_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::ExportPressed(ExportKind::Png));
}

// 台紙が作られる前に書き出す場所が選ばれたイベントが届くと、panicする。
#[test]
#[should_panic]
fn export_path_chosen_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::ExportPathChosen {
        kind: ExportKind::Png,
        path: PathBuf::from("sample.png"),
    });
}

// 台紙が作られる前に書き出しのダイアログが取り消されたイベントが届くと、panicする。
#[test]
#[should_panic]
fn export_cancelled_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::ExportCancelled);
}

// 台紙が作られる前に台紙を描いた結果が届くと、panicする。
#[test]
#[should_panic]
fn export_drawn_event_panics_before_the_sheet_is_made() {
    drawn(&mut Model::new(None), Some(vec![1, 2, 3]));
}

// 台紙が作られる前にPNGのファイルを書いた結果が届くと、panicする。
#[test]
#[should_panic]
fn export_file_written_event_panics_before_the_sheet_is_made() {
    written(&mut Model::new(None), true);
}
