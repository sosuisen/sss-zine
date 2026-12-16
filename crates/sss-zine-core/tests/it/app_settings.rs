use sss_zine_core::{Effect, Event, FileEffect, Model};

use super::images::model_with_sheet;
use super::saving::{model_with_image_and_selected_text, operations_of_the_artist, written};

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

// 設定のファイルがないとき、Shiftを押したリサイズは、比を保たない。
#[test]
fn shift_does_not_keep_the_ratio_without_a_settings_file() {
    assert!(!Model::new(None).shift_keeps_ratio());
}

// Shiftを押したリサイズが比を保つかを切り替えると、値が変わり、設定のファイルに書かれる。書かれた設定で起動すると、値が残る。元に戻しても、同じである。
#[test]
fn chosen_shift_resize_is_written_to_the_settings_and_read_at_the_next_launch() {
    let mut model = Model::new(None);

    let effects = model.handle(Event::ShiftKeepsRatioChosen(true));

    assert!(model.shift_keeps_ratio());
    let mut next = Model::new(Some(&written_settings(&effects)));
    assert!(next.shift_keeps_ratio());

    let effects = next.handle(Event::ShiftKeepsRatioChosen(false));

    assert!(!next.shift_keeps_ratio());
    assert!(!Model::new(Some(&written_settings(&effects))).shift_keeps_ratio());
}

// 設定の値が真偽値でないときと、項目がないときは、比を保たないとして読む。
#[test]
fn shift_resize_that_is_not_a_boolean_is_read_as_not_keeping_the_ratio() {
    for settings in [
        r#"{"shift_keeps_ratio": "true"}"#,
        r#"{"shift_keeps_ratio": 1}"#,
        r#"{"shift_keeps_ratio": null}"#,
        "{}",
    ] {
        assert!(
            !Model::new(Some(settings)).shift_keeps_ratio(),
            "{settings}"
        );
    }
}

// 切り替えは、台紙の変更ではない。保存していない変更にならない。保存が書けた後の台紙で確かめる。
#[test]
fn choosing_the_shift_resize_is_not_an_unsaved_change() {
    let mut model = model_with_sheet();
    written(&mut model, true);
    assert!(!model.has_unsaved_changes());

    model.handle(Event::ShiftKeepsRatioChosen(true));

    assert!(!model.has_unsaved_changes());
}

// ほかの設定を書くときも、切り替えた値は残る。背景色を選んだときに書かれる設定で確かめる。
#[test]
fn other_settings_writes_keep_the_chosen_shift_resize() {
    let mut model = model_with_sheet();
    model.handle(Event::ShiftKeepsRatioChosen(true));

    let effects = model.handle(Event::BackgroundColorChosen(sss_zine_core::RgbColor::new(
        0, 0, 128,
    )));

    assert!(Model::new(Some(&written_settings(&effects))).shift_keeps_ratio());
}

// 切り替えは、描き手の操作ではない。保存の失敗の表示は消えない。
#[test]
fn choosing_the_shift_resize_keeps_a_failed_save() {
    let mut model = model_with_sheet();
    written(&mut model, false);
    assert!(model.has_save_failed());

    model.handle(Event::ShiftKeepsRatioChosen(true));

    assert!(model.has_save_failed());
}

// 「描画関数フォルダーを開く」を押すと、描画関数のフォルダーを開くエフェクトが1つ出る。台紙がなくても、あっても出る。
#[test]
fn drawing_functions_folder_button_asks_to_open_the_folder_once() {
    for mut model in [Model::new(None), model_with_sheet()] {
        let effects = model.handle(Event::DrawingFunctionsFolderPressed);

        assert_eq!(
            effects,
            [Effect::File(FileEffect::OpenDrawingFunctionsFolder)]
        );
    }
}

// 描画関数のフォルダーを開けなかったことは、モデルに残る。次に開けたら、消える。
#[test]
fn failure_to_open_the_drawing_functions_folder_stays_until_it_opens() {
    let mut model = Model::new(None);
    assert!(!model.has_drawing_functions_folder_failed());

    model.handle(Event::DrawingFunctionsFolderOpened { succeeded: false });

    assert!(model.has_drawing_functions_folder_failed());

    model.handle(Event::DrawingFunctionsFolderOpened { succeeded: true });

    assert!(!model.has_drawing_functions_folder_failed());
}

// 描画関数のフォルダーを開けなかったことは、描き手の次の操作で消える。操作は、保存の失敗が消える操作と同じである。「描画関数フォルダーを開く」をもう一度押したときも消える。
#[test]
fn failure_to_open_the_drawing_functions_folder_is_forgotten_at_the_next_operation() {
    let mut operations = operations_of_the_artist();
    operations.push(("folder button", |model| {
        model.handle(Event::DrawingFunctionsFolderPressed);
    }));
    for (name, operate) in operations {
        let mut model = model_with_image_and_selected_text();
        model.handle(Event::DrawingFunctionsFolderOpened { succeeded: false });

        operate(&mut model);

        assert!(!model.has_drawing_functions_folder_failed(), "{name}");
    }
}
