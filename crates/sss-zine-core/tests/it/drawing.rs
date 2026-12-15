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
