use sss_zine_core::{
    DialogPosition, DialogPositionError, Effect, Event, FileEffect, FloatingDialog, Model,
};
use sss_zine_document::RgbColor;

use super::images::model_with_sheet;
use super::saving::written;

const DIALOGS: [FloatingDialog; 2] = [FloatingDialog::Format, FloatingDialog::DrawingOptions];

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn position(left: f32, top: f32) -> DialogPosition {
    DialogPosition::new(left, top).unwrap()
}

fn moved(dialog: FloatingDialog, left: f32, top: f32) -> Event {
    Event::DialogMoved {
        dialog,
        position: position(left, top),
    }
}

// 設定のファイルがないとき、覚えたダイアログの場所はない。
#[test]
fn no_dialog_position_is_kept_without_a_settings_file() {
    for dialog in DIALOGS {
        assert_eq!(Model::new(None).dialog_position(dialog), None);
    }
}

// ダイアログを動かすと、その場所が設定のファイルに書かれる。書かれた設定で起動すると、その場所が読まれる。「文字の書式」と「描画オプション」の場所は、別々に残る。端数のある場所も、そのまま残る。
#[test]
fn moved_dialogs_are_written_to_the_settings_and_read_at_the_next_launch() {
    let mut model = Model::new(None);

    model.handle(moved(FloatingDialog::Format, 120.5, 0.));
    let effects = model.handle(moved(FloatingDialog::DrawingOptions, 300., 40.25));

    let next = Model::new(Some(&written_settings(&effects)));
    for model in [&model, &next] {
        assert_eq!(
            model.dialog_position(FloatingDialog::Format),
            Some(position(120.5, 0.))
        );
        assert_eq!(
            model.dialog_position(FloatingDialog::DrawingOptions),
            Some(position(300., 40.25))
        );
    }
}

// 覚えた場所と同じ場所がまた届いても、設定のファイルは書かれない。
#[test]
fn the_same_dialog_position_again_writes_nothing() {
    for dialog in DIALOGS {
        let mut model = Model::new(None);
        let effects = model.handle(moved(dialog, 120., 80.));
        let mut next = Model::new(Some(&written_settings(&effects)));

        let effects = next.handle(moved(dialog, 120., 80.));

        assert_eq!(effects, []);
    }
}

// 設定のダイアログの場所が、数でないとき、負の数のとき、片方しかないときは、覚えた場所はないとして読む。
#[test]
fn dialog_position_that_cannot_be_understood_is_read_as_none() {
    for settings in [
        r#"{"format_dialog_left": "120", "format_dialog_top": 80}"#,
        r#"{"format_dialog_left": 120, "format_dialog_top": null}"#,
        r#"{"format_dialog_left": -1, "format_dialog_top": 80}"#,
        r#"{"format_dialog_left": 120, "format_dialog_top": -0.5}"#,
        r#"{"format_dialog_left": 120}"#,
        r#"{"format_dialog_top": 80}"#,
        r#"{"format_dialog_left": 120, "drawing_options_dialog_top": 80}"#,
    ] {
        let model = Model::new(Some(settings));
        for dialog in DIALOGS {
            assert_eq!(model.dialog_position(dialog), None, "{settings}");
        }
    }
}

// ダイアログを動かすことは、台紙の変更ではない。保存していない変更にならず、保存の失敗の表示も消えない。
#[test]
fn moving_a_dialog_is_not_an_unsaved_change_and_keeps_a_failed_save() {
    let mut saved = model_with_sheet();
    written(&mut saved, true);
    let mut failed = model_with_sheet();
    written(&mut failed, false);

    saved.handle(moved(FloatingDialog::Format, 120., 80.));
    failed.handle(moved(FloatingDialog::Format, 120., 80.));

    assert!(!saved.has_unsaved_changes());
    assert!(failed.has_save_failed());
}

// ほかの設定を書くときも、覚えたダイアログの場所は残る。背景色を選んだときに書かれる設定で確かめる。
#[test]
fn other_settings_writes_keep_the_dialog_positions() {
    let mut model = model_with_sheet();
    model.handle(moved(FloatingDialog::Format, 120., 80.));
    model.handle(moved(FloatingDialog::DrawingOptions, 300., 40.));

    let effects = model.handle(Event::BackgroundColorChosen(RgbColor::new(0, 0, 128)));

    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(
        next.dialog_position(FloatingDialog::Format),
        Some(position(120., 80.))
    );
    assert_eq!(
        next.dialog_position(FloatingDialog::DrawingOptions),
        Some(position(300., 40.))
    );
}

// ダイアログの場所の左と上は、0以上の有限の数である。負の数、無限大、NaNは、どちらでも作れない。
#[test]
fn dialog_position_is_made_only_of_finite_numbers_that_are_not_negative() {
    assert!(DialogPosition::new(0., 0.).is_ok());
    for side in [-0.5, f32::INFINITY, f32::NAN] {
        assert_eq!(
            DialogPosition::new(side, 80.),
            Err(DialogPositionError),
            "{side}"
        );
        assert_eq!(
            DialogPosition::new(120., side),
            Err(DialogPositionError),
            "{side}"
        );
    }
}
