use sss_zine_core::{Effect, Event, FileEffect, Model};
use sss_zine_document::RgbColor;

use super::images::model_with_sheet;
use super::saving::written;

const LIMIT: usize = 16;

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn gray(level: u8) -> RgbColor {
    RgbColor::new(level, level, level)
}

fn hex_codes(model: &Model) -> Vec<String> {
    model
        .color_history()
        .iter()
        .map(|color| color.to_hex())
        .collect()
}

// 設定のファイルがないときと、設定に履歴の項目がないとき、色の履歴は空である。
#[test]
fn color_history_is_empty_without_settings_or_without_its_entry() {
    assert!(Model::new(None).color_history().is_empty());
    assert!(Model::new(Some("{}")).color_history().is_empty());
}

// 使った色は、履歴のいちばん新しい所に入り、設定のファイルに書かれる。書かれた設定で起動すると、履歴は同じ順で残る。
#[test]
fn used_colors_are_kept_newest_first_and_read_at_the_next_launch() {
    let mut model = Model::new(None);

    model.handle(Event::ColorUsed(RgbColor::new(255, 0, 0)));
    let effects = model.handle(Event::ColorUsed(RgbColor::new(0, 128, 255)));

    assert_eq!(hex_codes(&model), ["#0080ff", "#ff0000"]);
    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(hex_codes(&next), ["#0080ff", "#ff0000"]);
}

// 履歴にある色をもう一度使うと、その色は1つのままで、いちばん新しい所へ動く。
#[test]
fn color_used_again_moves_to_the_newest_place_and_is_kept_once() {
    let mut model = Model::new(None);
    for level in [10, 20, 30] {
        model.handle(Event::ColorUsed(gray(level)));
    }

    let effects = model.handle(Event::ColorUsed(gray(10)));

    assert_eq!(hex_codes(&model), ["#0a0a0a", "#1e1e1e", "#141414"]);
    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(hex_codes(&next), ["#0a0a0a", "#1e1e1e", "#141414"]);
}

// 履歴は16個までである。17個目の色を使うと、いちばん古い色が消える。
#[test]
fn history_keeps_sixteen_colors_and_drops_the_oldest() {
    let mut model = Model::new(None);
    for level in 0..16 {
        model.handle(Event::ColorUsed(gray(level)));
    }
    assert_eq!(model.color_history().len(), LIMIT);
    assert_eq!(model.color_history().last(), Some(&gray(0)));

    model.handle(Event::ColorUsed(gray(16)));

    assert_eq!(model.color_history().len(), LIMIT);
    assert_eq!(model.color_history().first(), Some(&gray(16)));
    assert_eq!(model.color_history().last(), Some(&gray(1)));
}

// 色を使うことは、台紙の変更ではない。保存していない変更にならない。保存が書けた後の台紙で確かめる。
#[test]
fn using_a_color_is_not_an_unsaved_change() {
    let mut model = model_with_sheet();
    written(&mut model, true);
    assert!(!model.has_unsaved_changes());

    model.handle(Event::ColorUsed(gray(7)));

    assert!(!model.has_unsaved_changes());
}

// ほかの設定を書くときも、履歴は残る。縦横比固定を切り替えたときに書かれる設定で確かめる。
#[test]
fn other_settings_writes_keep_the_color_history() {
    let mut model = Model::new(None);
    model.handle(Event::ColorUsed(gray(7)));

    let effects = model.handle(Event::KeepsRatioChosen(false));

    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(hex_codes(&next), ["#070707"]);
}

// 設定の履歴は、色のコードの文字列のリストである。
#[test]
fn history_is_written_as_a_list_of_color_codes() {
    let mut model = Model::new(None);
    model.handle(Event::ColorUsed(RgbColor::new(255, 0, 0)));

    let effects = model.handle(Event::ColorUsed(RgbColor::new(0, 128, 255)));

    let file: serde_json::Value = serde_json::from_str(&written_settings(&effects)).unwrap();
    assert_eq!(
        file["color_history"],
        serde_json::json!(["#0080ff", "#ff0000"])
    );
}

// 設定の履歴がリストでないときは、空の履歴として読む。
#[test]
fn history_that_is_not_a_list_is_read_as_empty() {
    for settings in [
        r##"{"color_history": "#ff0000"}"##,
        r#"{"color_history": 3}"#,
        r#"{"color_history": null}"#,
        r##"{"color_history": {"0": "#ff0000"}}"##,
    ] {
        let model = Model::new(Some(settings));
        assert!(model.color_history().is_empty(), "{settings}");
    }
}

// 履歴の中の、色のコードでない要素は飛ばし、残りの色を同じ順で読む。
#[test]
fn entries_that_are_not_color_codes_are_skipped() {
    let settings =
        r##"{"color_history": ["#ff0000", 5, "red", "#12345", null, "00ff00", "#0000FF"]}"##;

    let model = Model::new(Some(settings));

    assert_eq!(hex_codes(&model), ["#ff0000", "#0000ff"]);
}

// 履歴に同じ色が2つあるときは、新しい側の1つだけを読む。
#[test]
fn color_that_is_twice_in_the_settings_is_read_once() {
    let settings = r##"{"color_history": ["#ff0000", "#00ff00", "#FF0000", "#0000ff"]}"##;

    let model = Model::new(Some(settings));

    assert_eq!(hex_codes(&model), ["#ff0000", "#00ff00", "#0000ff"]);
}

// 履歴に16個を超える色があるときは、新しい側の16個だけを読む。
#[test]
fn only_the_sixteen_newest_colors_of_the_settings_are_read() {
    let codes: Vec<String> = (0..18).map(|level| gray(level).to_hex()).collect();
    let settings = serde_json::json!({ "color_history": codes }).to_string();

    let model = Model::new(Some(&settings));

    assert_eq!(hex_codes(&model), codes[..LIMIT]);
}
