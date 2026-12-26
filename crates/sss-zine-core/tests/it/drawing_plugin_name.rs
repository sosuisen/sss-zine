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

// 名前空間のないファイル名を持つ描画オブジェクトは、同じファイル名のプラグインがないとき、名前空間を外すと同じファイル名になるプラグインを使う。
#[test]
fn drawing_without_a_namespace_finds_the_plugin_that_has_one() {
    let mut model = model_with_functions_at(&["circle.wasm", "shapes/example.star.wasm"]);

    let effects = click_opened_drawing(&mut model, "star.wasm");

    assert_eq!(effects, usage_of("shapes/example.star.wasm"));
}

// 同じファイル名のプラグインがあるときは、名前空間つきのプラグインが一覧で先に並んでいても、同じファイル名のほうを使う。
#[test]
fn plugin_with_the_same_file_name_wins_over_one_with_a_namespace() {
    let mut model = model_with_functions_at(&["a/example.star.wasm", "b/star.wasm"]);

    let effects = click_opened_drawing(&mut model, "star.wasm");

    assert_eq!(effects, usage_of("b/star.wasm"));
}

// 名前空間を外すと同じファイル名になるプラグインが2つあるときは、一覧で先に並ぶものを使う。
#[test]
fn first_listed_plugin_with_a_namespace_is_used_when_two_fit() {
    let mut model = model_with_functions_at(&["a/someone.star.wasm", "b/example.star.wasm"]);

    let effects = click_opened_drawing(&mut model, "star.wasm");

    assert_eq!(effects, usage_of("a/someone.star.wasm"));
}

// ファイル名の先頭が名前空間の形でないプラグインと、名前の後ろだけが同じプラグインは、使わない。名前空間つきのファイル名を持つ描画オブジェクトは、名前空間のないプラグインも、別の名前空間のプラグインも使わない。
#[test]
fn only_a_namespace_before_the_whole_file_name_is_taken_off() {
    for (place, plugin) in [
        ("Example.star.wasm", "star.wasm"),
        ("-example.star.wasm", "star.wasm"),
        (".star.wasm", "star.wasm"),
        ("examplestar.wasm", "star.wasm"),
        ("example.big-star.wasm", "star.wasm"),
        ("example.star.wasm", "tar.wasm"),
        ("star.wasm", "example.star.wasm"),
        ("someone.star.wasm", "example.star.wasm"),
    ] {
        let mut model = model_with_functions_at(&[place]);

        let effects = click_opened_drawing(&mut model, plugin);

        assert_eq!(effects, [], "{place} for {plugin}");
        assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Missing));
    }
}

fn open_drawing(model: &mut Model, plugin: &str) {
    open(
        model,
        drawing_manifest(drawing_entry_with("plugin", json!(plugin))),
    );
}

fn functions_at(places: &[&str]) -> Event {
    Event::DrawingFunctionsRead(
        places
            .iter()
            .map(|place| DrawingFunction {
                plugin: (*place).to_owned(),
                metadata: None,
            })
            .collect(),
    )
}

// 名前空間つきのプラグインが見つかった描画オブジェクトは、開いたときから、そのプラグインのファイル名を持つ。次に保存すると、その名前が書かれる。開いただけでは、未保存の変更にならない。
#[test]
fn opened_drawing_without_a_namespace_takes_the_file_name_of_the_plugin_that_was_found() {
    let mut model = model_with_functions_at(&["shapes/example.star.wasm"]);

    open_drawing(&mut model, "star.wasm");

    assert_eq!(drawings_of(&model)[0].plugin(), "example.star.wasm");
    assert!(!model.has_unsaved_changes());
}

// 描画関数の一覧が、ファイルを開いたあとに届いたときも、描画オブジェクトは、見つかったプラグインのファイル名を持つ。未保存の変更にはならない。
#[test]
fn drawing_takes_the_file_name_when_the_functions_arrive_after_the_file_is_opened() {
    let mut model = model_with_sheet();
    open_drawing(&mut model, "star.wasm");

    model.handle(functions_at(&["shapes/example.star.wasm"]));

    assert_eq!(drawings_of(&model)[0].plugin(), "example.star.wasm");
    assert!(!model.has_unsaved_changes());
}

// 未保存の変更があるときに描画関数の一覧が届いても、未保存の変更は残る。
#[test]
fn unsaved_changes_stay_when_the_functions_arrive() {
    let mut model = model_with_functions_at(&["shapes/star.wasm"]);
    open_drawing(&mut model, "star.wasm");
    let id = drawings_of(&model)[0].id();
    click_drawing(&mut model, id, 9);
    model.handle(Event::UsageReturned(Ok(star_usage())));
    change_value(&mut model, "points", Value::Integer(8));
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));
    assert!(model.has_unsaved_changes());

    model.handle(functions_at(&["shapes/example.star.wasm"]));

    assert_eq!(drawings_of(&model)[0].plugin(), "example.star.wasm");
    assert!(model.has_unsaved_changes());
}

// 同じファイル名のプラグインがある描画オブジェクトと、プラグインが見つからない描画オブジェクトは、ファイル名を変えない。
#[test]
fn drawing_keeps_its_file_name_when_a_plugin_has_it_or_no_plugin_fits() {
    for places in [
        &["star.wasm", "example.star.wasm"][..],
        &["example.circle.wasm"],
    ] {
        let mut model = model_with_functions_at(places);

        open_drawing(&mut model, "star.wasm");

        assert_eq!(drawings_of(&model)[0].plugin(), "star.wasm", "{places:?}");
    }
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
