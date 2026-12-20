use sss_zine_core::{Effect, Event, FileEffect, Model, WindowSize, WindowSizeError};
use sss_zine_document::RgbColor;

use super::images::model_with_sheet;
use super::saving::written;

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn size(width: f32, height: f32) -> WindowSize {
    WindowSize::new(width, height).unwrap()
}

// 設定のファイルがないとき、覚えた窓の大きさはない。
#[test]
fn no_window_size_is_kept_without_a_settings_file() {
    assert_eq!(Model::new(None).window_size(), None);
}

// 窓の大きさが変わると、その大きさが設定のファイルに書かれる。書かれた設定で起動すると、その大きさが読まれる。端数のある大きさも、そのまま残る。
#[test]
fn resized_window_is_written_to_the_settings_and_read_at_the_next_launch() {
    let mut model = Model::new(None);

    let effects = model.handle(Event::WindowResized(size(800.5, 600.25)));

    assert_eq!(model.window_size(), Some(size(800.5, 600.25)));
    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(next.window_size(), Some(size(800.5, 600.25)));
}

// 覚えた大きさと同じ大きさがまた届いても、設定のファイルは書かれない。起動のたびに書かないためである。
#[test]
fn the_same_window_size_again_writes_nothing() {
    let mut model = Model::new(None);
    let effects = model.handle(Event::WindowResized(size(800., 600.)));
    let mut next = Model::new(Some(&written_settings(&effects)));

    let effects = next.handle(Event::WindowResized(size(800., 600.)));

    assert_eq!(effects, []);
}

// 設定の窓の大きさが、数でないとき、0以下のとき、片方しかないときは、覚えた大きさはないとして読む。
#[test]
fn window_size_that_cannot_be_understood_is_read_as_none() {
    for settings in [
        r#"{"window_width": "800", "window_height": 600}"#,
        r#"{"window_width": 800, "window_height": null}"#,
        r#"{"window_width": 0, "window_height": 600}"#,
        r#"{"window_width": 800, "window_height": -1}"#,
        r#"{"window_width": 800}"#,
        r#"{"window_height": 600}"#,
        "{}",
    ] {
        assert_eq!(Model::new(Some(settings)).window_size(), None, "{settings}");
    }
}

// 窓の大きさの変化は、台紙の変更ではない。保存していない変更にならず、保存の失敗の表示も消えない。
#[test]
fn resizing_the_window_is_not_an_unsaved_change_and_keeps_a_failed_save() {
    let mut saved = model_with_sheet();
    written(&mut saved, true);
    let mut failed = model_with_sheet();
    written(&mut failed, false);

    saved.handle(Event::WindowResized(size(800., 600.)));
    failed.handle(Event::WindowResized(size(800., 600.)));

    assert!(!saved.has_unsaved_changes());
    assert!(failed.has_save_failed());
}

// ほかの設定を書くときも、覚えた窓の大きさは残る。背景色を選んだときに書かれる設定で確かめる。
#[test]
fn other_settings_writes_keep_the_window_size() {
    let mut model = model_with_sheet();
    model.handle(Event::WindowResized(size(800., 600.)));

    let effects = model.handle(Event::BackgroundColorChosen(RgbColor::new(0, 0, 128)));

    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(next.window_size(), Some(size(800., 600.)));
}

// 窓の大きさの幅と高さは、0より大きい有限の数である。0、負の数、無限大、NaNは、どちらの辺でも作れない。
#[test]
fn window_size_is_made_only_of_finite_sides_larger_than_zero() {
    assert!(WindowSize::new(0.5, 1.).is_ok());
    for side in [0., -1., f32::INFINITY, f32::NAN] {
        assert_eq!(WindowSize::new(side, 600.), Err(WindowSizeError), "{side}");
        assert_eq!(WindowSize::new(800., side), Err(WindowSizeError), "{side}");
    }
}
