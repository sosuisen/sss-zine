use drawing_function_api::{Argument, Field, FieldType, UsageInfo, Value};
use sss_zine_core::{Effect, Event, FileEffect};

use super::images::model_with_sheet;

const STAR: &str = "shapes/star.wasm";

// 描き手がメニューから描画関数を選ぶと、プラグインバージョンを省略した`usage`を呼ぶエフェクトが返る。
#[test]
fn choosing_a_drawing_function_calls_usage_without_a_plugin_version() {
    let mut model = model_with_sheet();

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

fn field(name: &str, field_type: FieldType) -> Field {
    Field {
        name: name.to_owned(),
        label: format!("{name}のラベル"),
        field_type,
    }
}

fn argument(name: &str, value: Value) -> Argument {
    Argument {
        name: name.to_owned(),
        value,
    }
}

fn star_usage() -> UsageInfo {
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

// `usage`が返ると、そのプラグインバージョンで、フィールドの初期値を引数にした`draw`を呼ぶエフェクトが返る。初期値のないseedには、選んだときの乱数が入る。
#[test]
fn returned_usage_calls_draw_with_the_default_values() {
    let mut model = model_with_sheet();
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
        })]
    );
}
