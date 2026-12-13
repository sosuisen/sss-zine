use std::path::PathBuf;

use sss_zine_core::{
    BackgroundColor, Effect, Event, FileEffect, MAX_SAVE_FILE_SIZE, Model, OpenFailure,
    ReadZineError, SheetSize, read_zine,
};

use super::images::model_with_sheet;
use super::reading::zip_of;
use super::saving::{manifest, saved, written};

const NAVY: BackgroundColor = BackgroundColor::new(0, 0, 128);
const PINK: BackgroundColor = BackgroundColor::new(255, 192, 203);

fn choose(model: &mut Model, color: BackgroundColor) -> Vec<Effect> {
    model.handle(Event::BackgroundColorChosen(color))
}

fn background(model: &Model) -> BackgroundColor {
    model.sheet().unwrap().background()
}

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn model_after_launch(settings: &str) -> Model {
    let mut model = Model::new(Some(settings));
    model.handle(Event::SheetSizeChosen(model.last_sheet_size()));
    model
}

fn open(model: &mut Model, bytes: Vec<u8>) {
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(bytes),
    });
}

fn file_with_sheet(sheet: &str) -> Vec<u8> {
    let manifest = format!(r#"{{"version": 1, "sheet": {sheet}, "objects": []}}"#);
    zip_of(&[("manifest.json", manifest.into_bytes())])
}

// 初めての起動で作った台紙の背景色は、白である。
#[test]
fn sheet_made_on_the_first_launch_is_white() {
    let model = model_with_sheet();

    assert_eq!(background(&model), BackgroundColor::WHITE);
    assert_eq!(model.last_background(), BackgroundColor::WHITE);
}

// 背景色を選ぶと、台紙の背景色が変わり、モデルは、設定のファイルに書く中身をエフェクトで返す。
#[test]
fn chosen_color_becomes_the_background_of_the_sheet() {
    let mut model = model_with_sheet();

    let effects = choose(&mut model, NAVY);

    assert_eq!(background(&model), NAVY);
    assert_eq!(model.last_background(), NAVY);
    written_settings(&effects);
}

// 設定のファイルに書いた背景色は、次の起動の前回の色になり、新しい台紙はその色で作られる。台紙のサイズも残る。
#[test]
fn chosen_color_is_used_for_the_sheet_of_the_next_launch() {
    let mut first = model_with_sheet();
    let effects = choose(&mut first, NAVY);

    let second = model_after_launch(&written_settings(&effects));

    assert_eq!(second.last_background(), NAVY);
    assert_eq!(background(&second), NAVY);
    assert_eq!(second.last_sheet_size(), first.last_sheet_size());
}

// 設定のファイルの背景色がない、文字列でない、色の形でないときは、白になる。台紙のサイズは読まれる。
#[test]
fn settings_without_a_readable_background_give_white() {
    for settings in [
        r#"{"sheet_width": 640, "sheet_height": 480}"#,
        r#"{"sheet_width": 640, "sheet_height": 480, "background": 123}"#,
        r##"{"sheet_width": 640, "sheet_height": 480, "background": "#12345"}"##,
        r#"{"sheet_width": 640, "sheet_height": 480, "background": "navy"}"#,
    ] {
        let model = model_after_launch(settings);

        assert_eq!(
            model.last_background(),
            BackgroundColor::WHITE,
            "{settings}"
        );
        assert_eq!(
            model.last_sheet_size(),
            SheetSize::new(640, 480).unwrap(),
            "{settings}"
        );
    }
}

// 台紙を作ったときに書く設定のファイルにも、前回の背景色が残る。
#[test]
fn settings_written_for_a_new_sheet_keep_the_last_background() {
    let mut first = model_with_sheet();
    let effects = choose(&mut first, PINK);
    let mut second = Model::new(Some(&written_settings(&effects)));

    let effects = second.handle(Event::SheetSizeChosen(SheetSize::new(640, 480).unwrap()));

    assert_eq!(
        Model::new(Some(&written_settings(&effects))).last_background(),
        PINK
    );
}

// 背景色は、保存のファイルの`sheet`に`#`と小文字の16進数6桁で書かれ、読み解くと同じ色に戻る。
#[test]
fn background_is_saved_in_the_sheet_and_read_back() {
    let mut model = model_with_sheet();
    choose(&mut model, PINK);

    let bytes = saved(&mut model);

    assert_eq!(manifest(&bytes)["sheet"]["background"], "#ffc0cb");
    let sheet = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();
    assert_eq!(sheet.background(), PINK);
}

// 背景色の項目がない保存のファイルは、白い台紙として開く。
#[test]
fn file_without_a_background_opens_white() {
    let bytes = file_with_sheet(r#"{"width": 640, "height": 480}"#);

    let sheet = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(sheet.background(), BackgroundColor::WHITE);
}

// 背景色の項目がnullの保存のファイルも、白い台紙として開く。
#[test]
fn file_with_a_null_background_opens_white() {
    let bytes = file_with_sheet(r#"{"width": 640, "height": 480, "background": null}"#);

    let sheet = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(sheet.background(), BackgroundColor::WHITE);
}

// 背景色の項目が色の形でない保存のファイルは、保存のファイルではない。大文字の16進数は読める。
#[test]
fn file_with_a_broken_background_is_invalid() {
    for background in [
        r##""#12345""##,
        r#""ffffff""#,
        r##""#gggggg""##,
        "255",
        "true",
        "[]",
        "{}",
    ] {
        let bytes = file_with_sheet(&format!(
            r#"{{"width": 640, "height": 480, "background": {background}}}"#
        ));

        assert_eq!(
            read_zine(&bytes, MAX_SAVE_FILE_SIZE).err(),
            Some(ReadZineError::Invalid),
            "{background}"
        );
    }
    let bytes = file_with_sheet(r##"{"width": 640, "height": 480, "background": "#FFC0CB"}"##);
    assert_eq!(
        read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap().background(),
        PINK
    );
}

// 保存のファイルを開くと、台紙はファイルの背景色になるが、前回の背景色は変わらない。
#[test]
fn opening_a_file_keeps_the_last_background() {
    let mut source = model_with_sheet();
    choose(&mut source, PINK);
    let mut model = model_with_sheet();
    choose(&mut model, NAVY);

    open(&mut model, saved(&mut source));

    assert_eq!(background(&model), PINK);
    assert_eq!(model.last_background(), NAVY);
    assert_eq!(model.open_failure(), None::<OpenFailure>);
}

// 今の台紙と同じ色を選んでも、色を覚えて設定のファイルに書く中身を返す。描き手の操作には数えないので、保存の失敗は消えない。別の色を選ぶと消える。
#[test]
fn choosing_the_current_color_keeps_the_save_failure() {
    let mut model = model_with_sheet();
    written(&mut model, false);

    let effects = choose(&mut model, BackgroundColor::WHITE);

    written_settings(&effects);
    assert!(model.has_save_failed());
    choose(&mut model, NAVY);
    assert!(!model.has_save_failed());
}

// 台紙が作られる前に背景色を選ぶイベントが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn background_color_chosen_panics_before_the_sheet_is_made() {
    let mut model = Model::new(None);

    choose(&mut model, NAVY);
}

// 色は、赤、緑、青の3つの値を持つ。不透明度は持たない。
#[test]
fn color_has_red_green_and_blue() {
    assert_eq!((PINK.red(), PINK.green(), PINK.blue()), (255, 192, 203));
    assert_eq!(BackgroundColor::WHITE, BackgroundColor::new(255, 255, 255));
}
