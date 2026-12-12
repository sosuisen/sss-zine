use std::path::PathBuf;

use sss_zine_core::{Effect, Event, Model, ScreenEffect, Sheet};

use super::images::model_with_sheet;
use super::saving::models_in_every_selection_state;

fn export_to(model: &mut Model, path: &str) -> (Sheet, PathBuf) {
    let mut effects = model.handle(Event::ExportPathChosen(PathBuf::from(path)));
    let Some(Effect::Screen(ScreenEffect::DrawSheetPng { sheet, path })) = effects.pop() else {
        panic!("missing the effect that draws the sheet");
    };
    assert_eq!(effects, []);
    (sheet, path)
}

// 「書き出す」が押されると、モデルは、PNGを書き出す場所を尋ねるエフェクトを返す。既定のファイル名は「無題.png」である。選択なし、画像を選択中、テキストオブジェクトを選択中のどの状態でも同じで、台紙も選択も変わらない。
#[test]
fn pressing_export_returns_the_effect_that_asks_where_to_export() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::ExportPressed);

        assert_eq!(
            effects,
            [Effect::Screen(ScreenEffect::AskExportPath {
                default_name: "無題.png".to_owned()
            })],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}

// 書き出す場所が選ばれると、モデルは、台紙をPNGに描くエフェクトを返す。エフェクトは、今の台紙と、選ばれた場所を持つ。どの選択の状態でも同じで、台紙も選択も変わらない。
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

// 選ばれた場所の拡張子が`.png`でないときは、末尾に`.png`が足される。`.png`のときは、そのままである。大文字と小文字は区別しない。
#[test]
fn chosen_path_without_the_png_extension_gets_it() {
    for (chosen, drawn) in [
        ("sample", "sample.png"),
        ("sample.txt", "sample.txt.png"),
        ("sample.zine", "sample.zine.png"),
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

// 台紙が作られる前に「書き出す」が押されたイベントが届くと、panicする。
#[test]
#[should_panic]
fn export_pressed_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::ExportPressed);
}

// 台紙が作られる前に書き出す場所が選ばれたイベントが届くと、panicする。
#[test]
#[should_panic]
fn export_path_chosen_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::ExportPathChosen(PathBuf::from("sample.png")));
}

// 台紙が作られる前に書き出しのダイアログが取り消されたイベントが届くと、panicする。
#[test]
#[should_panic]
fn export_cancelled_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::ExportCancelled);
}
