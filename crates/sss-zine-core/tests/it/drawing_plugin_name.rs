use serde_json::json;
use sss_zine_core::{DrawingFunction, DrawingPanel, Effect, Event, FileEffect, Model};

use drawing_function_api::Value;

use super::drawing::{change_value, click_drawing, drawing, drawings_of, star_usage};
use super::drawing_file::open;
use super::images::model_with_sheet;
use super::support::{drawing_entry_with, drawing_manifest};

fn model_with_functions_at(places: &[&str]) -> Model {
    let mut model = model_with_sheet();
    let functions = places
        .iter()
        .map(|place| DrawingFunction {
            plugin: (*place).to_owned(),
            metadata: None,
        })
        .collect();
    model.handle(Event::DrawingFunctionsRead(functions));
    model
}

fn click_opened_drawing(model: &mut Model, plugin: &str) -> Vec<Effect> {
    open(
        model,
        drawing_manifest(drawing_entry_with("plugin", json!(plugin))),
    );
    let id = drawings_of(model)[0].id();
    click_drawing(model, id, 9)
}

fn usage_of(place: &str) -> [Effect; 1] {
    [Effect::File(FileEffect::CallUsage {
        plugin: place.to_owned(),
        plugin_version: Some(1),
    })]
}

// 描画オブジェクトのプラグインは、ファイル名だけで探す。ファイルにフォルダーのパスが書かれていても、別のフォルダーにある同じファイル名のプラグインの場所で、`usage`を呼ぶ。
#[test]
fn plugin_of_a_drawing_is_found_by_its_file_name_in_another_folder() {
    let mut model = model_with_functions_at(&["circle.wasm", "new/star.wasm"]);

    let effects = click_opened_drawing(&mut model, "old/shapes/star.wasm");

    assert_eq!(effects, usage_of("new/star.wasm"));
}

// ファイル名だけが書かれた描画オブジェクトも、サブフォルダーにある同じファイル名のプラグインの場所で、`usage`を呼ぶ。
#[test]
fn plugin_of_a_drawing_with_only_a_file_name_is_found_in_a_folder() {
    let mut model = model_with_functions_at(&["new/star.wasm"]);

    let effects = click_opened_drawing(&mut model, "star.wasm");

    assert_eq!(effects, usage_of("new/star.wasm"));
}

// 同じファイル名のプラグインが2つのフォルダーにあるときは、一覧で先に並ぶものを使う。
#[test]
fn first_listed_plugin_is_used_when_two_have_the_same_file_name() {
    let mut model = model_with_functions_at(&["a/star.wasm", "b/star.wasm"]);

    let effects = click_opened_drawing(&mut model, "b/star.wasm");

    assert_eq!(effects, usage_of("a/star.wasm"));
}

// フォルダーの名前がファイル名と同じでも、ファイル名が違うプラグインは使わない。パネルは、プラグインがないことを示す。
#[test]
fn folder_with_the_file_name_of_the_plugin_does_not_match() {
    let mut model = model_with_functions_at(&["star.wasm/circle.wasm"]);

    let effects = click_opened_drawing(&mut model, "star.wasm");

    assert_eq!(effects, []);
    assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Missing));
}

// 同じファイル名のプラグインが2つあるとき、メニューで後ろに並ぶほうを選んで追加しても、描画オブジェクトはファイル名だけを持つ。そのため、値を変えたときの`draw`は、一覧で先に並ぶプラグインの場所で呼ぶ。
#[test]
fn drawing_added_from_the_second_of_two_plugins_is_drawn_again_by_the_first() {
    let mut model = model_with_functions_at(&["a/star.wasm", "b/star.wasm"]);
    model.handle(Event::DrawingFunctionChosen {
        plugin: "b/star.wasm".to_owned(),
        random: 7,
    });
    model.handle(Event::UsageReturned(Ok(star_usage())));
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));

    let effects = change_value(&mut model, "points", Value::Integer(8));

    let [Effect::File(FileEffect::CallDraw { plugin, .. })] = &effects[..] else {
        panic!("one draw is called");
    };
    assert_eq!(plugin, "a/star.wasm");
}
