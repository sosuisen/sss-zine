use drawing_function_api::{
    Argument, Field, FieldType, FrameSize, Localized, SvgSize, UsageInfo, ValidationError, Value,
};
use sss_zine_core::{
    AddDrawingFailure, DrawFailure, Drawing, DrawingFields, DrawingFunction,
    DrawingFunctionMetadata, DrawingPanel, DrawingSelectedEvent, Effect, Event, FileEffect,
    Language, Model, SelectedEvent, Selection, UsageFailure, without_plugin_extension,
};
use sss_zine_document::{DrawingObject, Object, ObjectId};

use super::images::model_with_sheet;
use super::support::svg;

pub(super) const STAR: &str = "shapes/star.wasm";
pub(super) const STAR_FILE: &str = "star.wasm";

pub(super) fn model_with_functions() -> Model {
    let mut model = model_with_sheet();
    model.handle(Event::DrawingFunctionsRead(vec![star_function()]));
    model
}

// 描き手がメニューから描画関数を選ぶと、プラグインバージョンを省略した`usage`を呼ぶエフェクトが返る。
#[test]
fn choosing_a_drawing_function_calls_usage_without_a_plugin_version() {
    let mut model = model_with_functions();

    let effects = model.handle(Event::DrawingFunctionChosen {
        plugin: STAR.to_owned(),
        random: 7,
    });

    assert_eq!(
        effects,
        [Effect::File(FileEffect::CallUsage {
            plugin: STAR.to_owned(),
            plugin_version: None,
        })]
    );
}

pub(super) fn field(name: &str, field_type: FieldType) -> Field {
    Field {
        name: name.to_owned(),
        label: vec![Localized::new("ja", &format!("{name}のラベル"))],
        field_type,
    }
}

pub(super) fn argument(name: &str, value: Value) -> Argument {
    Argument {
        name: name.to_owned(),
        value,
    }
}

pub(super) fn star_usage() -> UsageInfo {
    UsageInfo {
        plugin_version: 2,
        fields: vec![
            field(
                "points",
                FieldType::Integer {
                    min: 3,
                    max: 20,
                    default: 5,
                },
            ),
            field("seed", FieldType::Seed { default: None }),
        ],
    }
}

// `usage`が返ると、そのプラグインバージョンで、フィールドの初期値を引数にした`draw`を呼ぶエフェクトが返る。枠はまだないので、枠の大きさは渡さない。初期値のないseedには、選んだときの乱数が入る。
#[test]
fn returned_usage_calls_draw_with_the_default_values_and_no_frame_size() {
    let mut model = model_with_functions();
    model.handle(Event::DrawingFunctionChosen {
        plugin: STAR.to_owned(),
        random: 7,
    });

    let effects = model.handle(Event::UsageReturned(Ok(star_usage())));

    assert_eq!(
        effects,
        [Effect::File(FileEffect::CallDraw {
            plugin: STAR.to_owned(),
            plugin_version: 2,
            arguments: vec![
                argument("points", Value::Integer(5)),
                argument("seed", Value::Seed(7)),
            ],
            frame: None,
        })]
    );
}

pub(super) fn drawing(width: f64, height: f64) -> Drawing {
    Drawing {
        svg: svg(width as u32, height as u32),
        size: SvgSize { width, height },
    }
}

pub(super) fn drawings_of(model: &Model) -> Vec<DrawingObject> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .filter_map(Object::as_drawing)
        .cloned()
        .collect()
}

// 追加のときの2度の`draw`が返ると、描画オブジェクトが、台紙の中央に、SVGの幅と高さの枠で追加され、選択される。描画オブジェクトは、プラグインのファイル名、プラグインバージョン、`draw`に渡した引数、返ったSVGを持つ。フォルダーのパスは持たない。
#[test]
fn returned_drawing_is_added_at_the_center_and_selected() {
    let mut model = model_with_functions();
    model.handle(Event::DrawingFunctionChosen {
        plugin: STAR.to_owned(),
        random: 7,
    });
    model.handle(Event::UsageReturned(Ok(star_usage())));
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));

    let effects = model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));

    assert_eq!(effects, []);
    let [added] = &drawings_of(&model)[..] else {
        panic!("one drawing is added");
    };
    assert_eq!(
        (added.x(), added.y(), added.width(), added.height()),
        (400., 350., 200., 100.)
    );
    assert_eq!(added.plugin(), STAR_FILE);
    assert_eq!(added.plugin_version(), 2);
    assert_eq!(
        added.arguments(),
        [
            argument("points", Value::Integer(5)),
            argument("seed", Value::Seed(7)),
        ]
    );
    assert_eq!(added.svg(), Some(svg(200, 100).as_str()));
    assert_eq!(model.selection(), Selection::DrawingSelected(added.id()));
}

// 追加のときの1度目の`draw`が返ると、まだ描画オブジェクトを追加せず、そのSVGの大きさから作った枠の大きさを渡して、同じ引数で2度目の`draw`を呼ぶエフェクトが返る。
#[test]
fn first_draw_of_an_add_calls_draw_again_with_the_frame_size_made_from_the_svg() {
    let mut model = model_with_functions();
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Ok(star_usage())));

    let effects = model.handle(Event::DrawReturned(Ok(drawing(150.5, 99.6))));

    assert_eq!(
        effects,
        [Effect::File(FileEffect::CallDraw {
            plugin: STAR.to_owned(),
            plugin_version: 2,
            arguments: vec![
                argument("points", Value::Integer(5)),
                argument("seed", Value::Seed(7)),
            ],
            frame: FrameSize::new(151., 100.),
        })]
    );
    assert_eq!(drawings_of(&model), []);
}

// 追加のときの2度目の`draw`が成功すると、描画オブジェクトは2度目のSVGを持つ。枠は、1度目のSVGの大きさから作ったままで、2度目のSVGの大きさが違っても作り直さない。
#[test]
fn successful_second_draw_of_an_add_gives_its_svg_in_the_frame_of_the_first() {
    let mut model = model_with_functions();
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Ok(star_usage())));
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));

    model.handle(Event::DrawReturned(Ok(drawing(50., 60.))));

    let [added] = &drawings_of(&model)[..] else {
        panic!("one drawing is added");
    };
    assert_eq!(
        (added.x(), added.y(), added.width(), added.height()),
        (400., 350., 200., 100.)
    );
    assert_eq!(added.svg(), Some(svg(50, 60).as_str()));
}

// 追加のときの2度目の`draw`が失敗すると、1度目のSVGを持つ描画オブジェクトが、そのSVGの大きさの枠で追加される。
#[test]
fn failed_second_draw_of_an_add_adds_the_drawing_with_the_first_svg() {
    let mut model = model_with_functions();
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Ok(star_usage())));
    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));

    let effects = model.handle(Event::DrawReturned(Err(DrawFailure::Failed)));

    assert_eq!(effects, []);
    let [added] = &drawings_of(&model)[..] else {
        panic!("one drawing is added");
    };
    assert_eq!((added.width(), added.height()), (200., 100.));
    assert_eq!(added.svg(), Some(svg(200, 100).as_str()));
}

pub(super) fn add_drawing(model: &mut Model, drawn: Drawing) -> DrawingObject {
    model.handle(Event::DrawingFunctionChosen {
        plugin: STAR.to_owned(),
        random: 7,
    });
    model.handle(Event::UsageReturned(Ok(star_usage())));
    model.handle(Event::DrawReturned(Ok(drawn.clone())));
    model.handle(Event::DrawReturned(Ok(drawn)));
    drawings_of(model).pop().unwrap()
}

// 枠の幅と高さは、SVGの幅と高さを整数に丸め、1から16384の間に収めたものである。
#[test]
fn frame_size_is_rounded_and_kept_between_1_and_16384() {
    let mut model = model_with_functions();

    let small = add_drawing(&mut model, drawing(150.5, 0.4));
    let large = add_drawing(&mut model, drawing(16384.4, 1e300));

    assert_eq!((small.width(), small.height()), (151., 1.));
    assert_eq!((large.width(), large.height()), (16384., 16384.));
}

// アプリが起動したことを知らせると、描画関数のフォルダーを読むエフェクトが返る。台紙が作られる前でもよい。言語は設定にあるので、設定のファイルは書かない。
#[test]
fn start_reads_the_folder_of_the_drawing_functions() {
    let mut model = Model::new(Some(r#"{"language": "en"}"#));

    let effects = model.handle(Event::Started { os_language: None });

    assert_eq!(effects, [Effect::File(FileEffect::ReadDrawingFunctions)]);
}

pub(super) fn star_function() -> DrawingFunction {
    DrawingFunction {
        plugin: STAR.to_owned(),
        metadata: Some(DrawingFunctionMetadata {
            name: vec![Localized::new("en", "Star"), Localized::new("ja", "星")],
            description: vec![
                Localized::new("en", "Draws a star."),
                Localized::new("ja", "星を描きます。"),
            ],
        }),
    }
}

// 読んだ描画関数の一覧を、メタデータのすべての言語の文字とともに、コアが持つ。メニューの名前は、メタデータの表示名で、メタデータのないプラグインは拡張子を外したファイルの名前である。
#[test]
fn read_drawing_functions_are_kept_with_their_menu_names() {
    let mut model = Model::new(None);
    model.handle(Event::Started { os_language: None });
    let broken = DrawingFunction {
        plugin: "shapes/broken.wasm".to_owned(),
        metadata: None,
    };

    let effects = model.handle(Event::DrawingFunctionsRead(vec![
        star_function(),
        broken.clone(),
    ]));

    assert_eq!(effects, []);
    assert_eq!(model.drawing_functions(), [star_function(), broken]);
    let names: Vec<_> = model
        .drawing_functions()
        .iter()
        .map(|function| function.menu_name("ja"))
        .collect();
    assert_eq!(names, ["星", "broken"]);
}

// メニューの名前と解説は、指定した言語の文字である。その言語の文字がなければ、英語の文字である。
#[test]
fn menu_name_and_description_are_the_texts_in_the_given_language() {
    let star = star_function();

    let texts =
        ["ja", "en", "fr"].map(|language| (star.menu_name(language), star.description(language)));

    assert_eq!(
        texts,
        [
            ("星", "星を描きます。"),
            ("Star", "Draws a star."),
            ("Star", "Draws a star."),
        ]
    );
}

// 解説のないメタデータと、メタデータのない描画関数の解説は、空である。
#[test]
fn description_without_texts_or_without_metadata_is_empty() {
    let silent = DrawingFunction {
        plugin: STAR.to_owned(),
        metadata: Some(DrawingFunctionMetadata {
            name: vec![Localized::new("en", "Star")],
            description: Vec::new(),
        }),
    };
    let broken = DrawingFunction {
        plugin: STAR.to_owned(),
        metadata: None,
    };

    assert_eq!(
        (silent.description("ja"), broken.description("ja")),
        ("", "")
    );
}

// メタデータのない描画関数のメニューの名前は、拡張子`.wasm`を外したファイルの名前である。フォルダーの名前は付かない。
#[test]
fn menu_name_of_a_function_without_metadata_is_the_file_name_without_the_extension() {
    let names = ["other.wasm", "shapes/round/circle.wasm"].map(|plugin| {
        DrawingFunction {
            plugin: plugin.to_owned(),
            metadata: None,
        }
        .menu_name("ja")
        .to_owned()
    });

    assert_eq!(names, ["other", "circle"]);
}

// プラグインの場所から外れるのは、末尾の小文字の`.wasm`だけである。フォルダーの名前は残る。末尾が`.wasm`でない場所は、そのままである。
#[test]
fn only_a_trailing_lower_case_extension_is_removed_from_the_place_of_a_plugin() {
    let shown = [
        "shapes/star.wasm",
        "shapes/star",
        "shapes/star.WASM",
        "shapes/star.wasm.bak",
        "a.wasm/star.wasm",
        "star.wasm.wasm",
    ]
    .map(without_plugin_extension);

    assert_eq!(
        shown,
        [
            "shapes/star",
            "shapes/star",
            "shapes/star.WASM",
            "shapes/star.wasm.bak",
            "a.wasm/star",
            "star.wasm",
        ]
    );
}

// ファイルの名前が`.wasm`だけの場所は、そのままである。一覧は、この名前を拡張子とみなさない。空の名前を出さないためである。
#[test]
fn place_whose_file_name_is_only_the_extension_is_kept() {
    let shown = [".wasm", "shapes/.wasm"].map(without_plugin_extension);

    assert_eq!(shown, [".wasm", "shapes/.wasm"]);
}

// 起動のときの一覧にない場所の描画関数を選ぶのは、契約の違反である。メニューは、一覧から作るためである。
#[test]
#[should_panic(expected = "contract")]
fn choosing_a_drawing_function_out_of_the_list_breaks_the_contract() {
    let mut model = model_with_functions();

    model.handle(Event::DrawingFunctionChosen {
        plugin: "../outside.wasm".to_owned(),
        random: 7,
    });
}

pub(super) fn choose_star(model: &mut Model) {
    model.handle(Event::DrawingFunctionChosen {
        plugin: STAR.to_owned(),
        random: 7,
    });
}

// `usage`が失敗すると、描画オブジェクトを追加せず、使えないプラグインだったことがコアに残る。
#[test]
fn failed_usage_adds_nothing_and_leaves_an_unusable_failure() {
    let mut model = model_with_functions();
    choose_star(&mut model);

    let effects = model.handle(Event::UsageReturned(Err(UsageFailure::Unusable)));

    assert_eq!(effects, []);
    assert_eq!(drawings_of(&model), []);
    assert_eq!(
        model.add_drawing_failure(),
        Some(&AddDrawingFailure::Unusable)
    );
}

// 追加のときの1度目の`draw`が失敗すると、描画オブジェクトを追加せず、`draw`の失敗がコアに残る。2度目の`draw`は呼ばない。
#[test]
fn failed_draw_adds_nothing_and_leaves_the_draw_failure() {
    let mut model = model_with_functions();
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Ok(star_usage())));
    let failure = DrawFailure::Invalid(vec![ValidationError {
        name: "points".to_owned(),
        message: vec![Localized::new("ja", "多すぎます")],
    }]);

    let effects = model.handle(Event::DrawReturned(Err(failure.clone())));

    assert_eq!(effects, []);
    assert_eq!(drawings_of(&model), []);
    assert_eq!(
        model.add_drawing_failure(),
        Some(&AddDrawingFailure::Draw(failure))
    );
}

// 追加の失敗は、描き手の操作でない出来事では消えず、次に描き手が何かすると消える。
#[test]
fn add_failure_stays_until_the_next_thing_that_the_artist_does() {
    let mut model = model_with_functions();
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Err(UsageFailure::Unusable)));

    model.handle(Event::ViewResized {
        width: 800.,
        height: 600.,
    });
    let after_resize = model.add_drawing_failure().cloned();
    model.handle(Event::AddTextPressed);

    assert_eq!(after_resize, Some(AddDrawingFailure::Unusable));
    assert_eq!(model.add_drawing_failure(), None);
}

// 描画オブジェクトを追加した後の描画オプションパネルは、`usage`が返したフィールドと、`draw`に渡した値を持つ。
#[test]
fn panel_after_adding_has_the_fields_and_the_drawn_values() {
    let mut model = model_with_functions();

    add_drawing(&mut model, drawing(200., 100.));

    assert_eq!(
        model.drawing_panel(),
        Some(&DrawingPanel::Fields(DrawingFields {
            fields: star_usage().fields,
            values: vec![Value::Integer(5), Value::Seed(7)],
            failure: None,
        }))
    );
}

pub(super) fn click_drawing(model: &mut Model, id: ObjectId, random: u32) -> Vec<Effect> {
    model.handle(Event::DrawingClicked { id, random })
}

// 描き手が描画オブジェクトを選択すると、その描画オブジェクトは選択され、そのプラグインバージョンで`usage`を呼ぶエフェクトが返る。
#[test]
fn clicking_a_drawing_selects_it_and_calls_usage_of_its_plugin_version() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    model.handle(Event::AddTextPressed);

    let effects = click_drawing(&mut model, added.id(), 9);

    assert_eq!(model.selection(), Selection::DrawingSelected(added.id()));
    assert_eq!(
        effects,
        [Effect::File(FileEffect::CallUsage {
            plugin: STAR.to_owned(),
            plugin_version: Some(2),
        })]
    );
}

fn clicked_drawing(model: &mut Model) -> ObjectId {
    let added = add_drawing(model, drawing(200., 100.));
    model.handle(Event::AddTextPressed);
    click_drawing(model, added.id(), 9);
    added.id()
}

// 描画オブジェクトを選択したときの`usage`が失敗すると、パネルは、使えないプラグインであることを示す。
#[test]
fn failed_usage_of_a_selected_drawing_shows_an_unusable_plugin() {
    let mut model = model_with_functions();
    clicked_drawing(&mut model);

    let effects = model.handle(Event::UsageReturned(Err(UsageFailure::Unusable)));

    assert_eq!(effects, []);
    assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Unusable));
    assert_eq!(model.add_drawing_failure(), None);
}

// 描画オブジェクトを選択したときの`usage`が互換性がないと返すと、パネルは、互換性がないことを示す。
#[test]
fn incompatible_usage_of_a_selected_drawing_shows_it() {
    let mut model = model_with_functions();
    clicked_drawing(&mut model);

    model.handle(Event::UsageReturned(Err(UsageFailure::Incompatible)));

    assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Incompatible));
}

pub(super) fn change_value(model: &mut Model, name: &str, value: Value) -> Vec<Effect> {
    model
        .selected_drawing_mut()
        .unwrap()
        .handle(DrawingSelectedEvent::ValueChanged {
            name: name.to_owned(),
            value,
        })
}

// 入力欄の値が変わると、入力欄のすべての値を引数にして、描画オブジェクトのプラグインバージョンと今の枠の大きさで`draw`を呼ぶエフェクトが返る。エフェクトのプラグインは、ファイル名で探した、サブフォルダーつきの場所である。
#[test]
fn changed_value_calls_draw_with_all_the_values_and_the_current_frame_size() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));

    let effects = change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(
        effects,
        [Effect::File(FileEffect::CallDraw {
            plugin: STAR.to_owned(),
            plugin_version: 2,
            arguments: vec![
                argument("points", Value::Integer(8)),
                argument("seed", Value::Seed(7)),
            ],
            frame: FrameSize::new(200., 100.),
        })]
    );
}

// 入力欄の値の変更で`draw`が成功すると、描画オブジェクトの引数とSVGが新しい組に替わる。SVGの大きさが前と違っても、枠は変わらない。
#[test]
fn successful_draw_replaces_the_arguments_and_the_svg_but_not_the_frame() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    change_value(&mut model, "points", Value::Integer(8));

    let effects = model.handle(Event::DrawReturned(Ok(drawing(50., 60.))));

    assert_eq!(effects, []);
    let [changed] = &drawings_of(&model)[..] else {
        panic!("one drawing");
    };
    assert_eq!(
        changed.arguments(),
        [
            argument("points", Value::Integer(8)),
            argument("seed", Value::Seed(7)),
        ]
    );
    assert_eq!(changed.svg(), Some(svg(50, 60).as_str()));
    assert_eq!(
        (changed.x(), changed.y(), changed.width(), changed.height()),
        (added.x(), added.y(), added.width(), added.height())
    );
}

// 入力欄の値の変更で`draw`が失敗すると、パネルにエラーが出る。描画オブジェクトの引数とSVGは変わらず、失敗した値は入力欄に残る。
#[test]
fn failed_draw_shows_the_failure_and_keeps_the_drawing_and_the_inputs() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    change_value(&mut model, "points", Value::Integer(8));

    model.handle(Event::DrawReturned(Err(DrawFailure::Failed)));

    assert_eq!(drawings_of(&model), [added]);
    assert_eq!(
        model.drawing_panel(),
        Some(&DrawingPanel::Fields(DrawingFields {
            fields: star_usage().fields,
            values: vec![Value::Integer(8), Value::Seed(7)],
            failure: Some(DrawFailure::Failed),
        }))
    );
}

// `draw`が失敗した後に、次の`draw`が成功すると、パネルのエラーは消える。
#[test]
fn successful_draw_after_a_failure_clears_the_failure() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));
    change_value(&mut model, "points", Value::Integer(8));
    model.handle(Event::DrawReturned(Err(DrawFailure::Failed)));
    change_value(&mut model, "points", Value::Integer(9));

    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));

    let Some(DrawingPanel::Fields(inputs)) = model.drawing_panel() else {
        panic!("the panel shows the inputs");
    };
    assert_eq!(inputs.failure, None);
}

// 描画オブジェクトのほかのオブジェクトが選択されると、描画オプションパネルはなくなる。
#[test]
fn selecting_another_object_removes_the_panel() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));

    model.handle(Event::AddTextPressed);

    assert_eq!(model.drawing_panel(), None);
}

// 初期値のないseedのフィールドが2つあっても、どちらにも同じ乱数が入る。
#[test]
fn two_seeds_without_a_default_get_the_same_random_number() {
    let mut model = model_with_functions();
    choose_star(&mut model);

    let effects = model.handle(Event::UsageReturned(Ok(UsageInfo {
        plugin_version: 1,
        fields: vec![
            field("a", FieldType::Seed { default: None }),
            field("b", FieldType::Seed { default: None }),
        ],
    })));

    let [Effect::File(FileEffect::CallDraw { arguments, .. })] = &effects[..] else {
        panic!("one draw");
    };
    assert_eq!(
        arguments,
        &[argument("a", Value::Seed(7)), argument("b", Value::Seed(7))]
    );
}

// 画像やテキストオブジェクトのIDを持つ`DrawingClicked`は、何もしない。選択は変わらず、エフェクトも返らない。
#[test]
fn drawing_clicked_with_the_id_of_another_object_does_nothing() {
    let mut model = model_with_functions();
    model.handle(Event::AddTextPressed);
    let text = model.sheet().unwrap().objects()[0].id();
    model.handle(Event::AddTextPressed);
    let selection = model.selection();

    assert_eq!(click_drawing(&mut model, text, 9), []);

    assert_eq!(model.selection(), selection);
}

// 描画オブジェクトのIDを持つ`ObjectClicked`は、契約の違反である。描画オブジェクトの選択には、乱数を持つ`DrawingClicked`を使う。
#[test]
#[should_panic(expected = "contract")]
fn object_clicked_with_a_drawing_breaks_the_contract() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    model.handle(Event::AddTextPressed);

    model.handle(Event::ObjectClicked(added.id()));
}

// フィールドの制約に合わない値の`ValueChanged`は、契約の違反である。入力欄は、合わない値を受け付けないためである。
#[test]
#[should_panic(expected = "contract")]
fn value_that_does_not_fit_the_field_breaks_the_contract() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));

    change_value(&mut model, "points", Value::Integer(21));
}

// 描画オブジェクトは、ほかのオブジェクトと同じく、ドラッグで動き、削除できる。
#[test]
fn drawing_can_be_moved_and_deleted() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));

    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::Dragged { x: 10.4, y: -5.6 });
    let moved = drawings_of(&model)[0].clone();
    model.handle(Event::ObjectDeleted(added.id()));

    assert_eq!((moved.x(), moved.y()), (10., -6.));
    assert_eq!(drawings_of(&model), []);
    assert_eq!(model.selection(), Selection::NoSelection);
    assert_eq!(model.drawing_panel(), None);
}

// 選択されている描画オブジェクトをもう一度クリックしても、何も起きない。入力欄の値は、そのまま残る。
#[test]
fn clicking_the_selected_drawing_does_nothing() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    change_value(&mut model, "points", Value::Integer(8));
    model.handle(Event::DrawReturned(Err(DrawFailure::Failed)));
    let panel = model.drawing_panel().cloned();

    let effects = click_drawing(&mut model, added.id(), 9);

    assert_eq!(effects, []);
    assert_eq!(model.drawing_panel().cloned(), panel);
}

// 描画関数を選ぶことと、描画オブジェクトを選択することは、描き手の操作なので、前の追加の失敗を消す。
#[test]
fn choosing_a_function_and_clicking_a_drawing_clear_the_add_failure() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    model.handle(Event::AddTextPressed);
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Err(UsageFailure::Unusable)));

    click_drawing(&mut model, added.id(), 9);
    let after_click = model.add_drawing_failure().cloned();
    model.handle(Event::UsageReturned(Ok(star_usage())));
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Err(UsageFailure::Unusable)));
    choose_star(&mut model);

    assert_eq!(after_click, None);
    assert_eq!(model.add_drawing_failure(), None);
}

// 描画オブジェクトが2つあるとき、入力欄の値の変更で描き直されるのは、選択されている描画オブジェクトだけである。
#[test]
fn successful_draw_replaces_only_the_selected_drawing() {
    let mut model = model_with_functions();
    let first = add_drawing(&mut model, drawing(200., 100.));
    let second = add_drawing(&mut model, drawing(200., 100.));
    change_value(&mut model, "points", Value::Integer(8));

    model.handle(Event::DrawReturned(Ok(drawing(50., 60.))));

    let [unchanged, changed] = &drawings_of(&model)[..] else {
        panic!("two drawings");
    };
    assert_ne!(first.id(), second.id());
    assert_eq!(unchanged, &first);
    assert_eq!(changed.id(), second.id());
    assert_eq!(changed.svg(), Some(svg(50, 60).as_str()));
}

// 台紙を作る前の`DrawingFunctionChosen`は、契約の違反である。描画オブジェクトは、台紙の上にしか置けない。
#[test]
#[should_panic(expected = "contract")]
fn drawing_function_chosen_before_the_sheet_breaks_the_contract() {
    let mut model = Model::new(None);
    model.handle(Event::DrawingFunctionsRead(vec![star_function()]));

    choose_star(&mut model);
}

// 入力欄の値を変えることは、描き手の操作なので、`draw`の結果を待たずに、前の追加の失敗を消す。
#[test]
fn changing_a_value_clears_the_add_failure() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));
    choose_star(&mut model);
    model.handle(Event::UsageReturned(Err(UsageFailure::Unusable)));

    change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(model.add_drawing_failure(), None);
}

// `usage`を頼んでいないときの`UsageReturned`は、契約の違反である。
#[test]
#[should_panic(expected = "contract")]
fn usage_returned_without_a_call_breaks_the_contract() {
    let mut model = model_with_functions();

    model.handle(Event::UsageReturned(Ok(star_usage())));
}

// `draw`を頼んでいないときの`DrawReturned`は、契約の違反である。
#[test]
#[should_panic(expected = "contract")]
fn draw_returned_without_a_call_breaks_the_contract() {
    let mut model = model_with_functions();

    model.handle(Event::DrawReturned(Ok(drawing(200., 100.))));
}

// どの入力欄にもない名前の`ValueChanged`は、契約の違反である。
#[test]
#[should_panic(expected = "contract")]
fn value_of_an_unknown_field_breaks_the_contract() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));

    change_value(&mut model, "corners", Value::Integer(8));
}

// パネルが入力欄を出していないときの`ValueChanged`は、何もしない。取り消しで入力欄が消えた後に、欄の値が届いたときである。
#[test]
fn value_changed_without_the_inputs_does_nothing() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    model.handle(Event::AddTextPressed);
    click_drawing(&mut model, added.id(), 9);
    model.handle(Event::UsageReturned(Err(UsageFailure::Unusable)));
    let before = model.sheet().unwrap().clone();

    let effects = change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(effects, []);
    assert_eq!(model.sheet(), Some(&before));
    assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Unusable));
}

// 台紙の上にない描画オブジェクトのクリックは、何もしない。削除した直後の項目へのクリックが、描き直しの前に届いたときである。
#[test]
fn click_on_a_deleted_drawing_does_nothing() {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    model.handle(Event::ObjectDeleted(added.id()));

    let effects = click_drawing(&mut model, added.id(), 9);

    assert_eq!(effects, []);
    assert_eq!(model.selection(), Selection::NoSelection);
    assert_eq!(model.drawing_panel(), None);
}

// 描画オプションのパネルが出ているときに言語を変えても、`usage`も`draw`も呼ばず、設定を書くだけである。パネルは、すべての言語の文を持ったまま残る。
#[test]
fn changing_the_language_calls_neither_usage_nor_draw_and_keeps_every_language() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));
    change_value(&mut model, "points", Value::Integer(8));
    model.handle(Event::DrawReturned(Err(DrawFailure::Invalid(vec![
        ValidationError {
            name: "points".to_owned(),
            message: vec![
                Localized::new("en", "Too many"),
                Localized::new("ja", "多すぎます"),
            ],
        },
    ]))));
    let panel = model.drawing_panel().cloned();

    for language in [Language::Japanese, Language::English] {
        let effects = model.handle(Event::LanguageChosen(language));

        assert!(
            matches!(
                effects.as_slice(),
                [Effect::File(FileEffect::WriteSettings(_))]
            ),
            "{effects:?}"
        );
        assert_eq!(model.drawing_panel().cloned(), panel);
    }
}
