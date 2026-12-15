use drawing_function_api::{Value, limits};
use serde_json::json;

use super::drawing::{argument, drawings_of, model_with_functions};
use super::drawing_file::open;
use super::reading::zip_of;

fn file_with_svg(svg: &str) -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [{
            "type": "drawing",
            "x": 1, "y": 2, "width": 20, "height": 10,
            "plugin": "shapes/star.wasm",
            "plugin_version": 1,
            "arguments": [{ "name": "fill", "type": "color", "value": "ffd700ff" }],
            "file": "drawings/1.svg"
        }]
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("drawings/1.svg", svg.as_bytes().to_vec()),
    ])
}

fn long_svg() -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10">{}</svg>"#,
        " ".repeat(limits::SVG_BYTES)
    )
}

// 保存のファイルのSVGが長さの上限を超えると、開いた描画オブジェクトは絵を持たない。枠、プラグイン、プラグインバージョン、引数は戻る。
#[test]
fn drawing_with_a_too_long_svg_opens_without_a_picture() {
    let mut model = model_with_functions();

    open(&mut model, file_with_svg(&long_svg()));

    let [opened] = &drawings_of(&model)[..] else {
        panic!("one drawing is opened");
    };
    assert_eq!(
        (
            opened.svg(),
            opened.x(),
            opened.y(),
            opened.width(),
            opened.height(),
            opened.plugin(),
            opened.plugin_version(),
            opened.arguments(),
        ),
        (
            None,
            1,
            2,
            20,
            10,
            "shapes/star.wasm",
            1,
            &[argument("fill", Value::Color("ffd700ff".to_owned()))][..],
        )
    );
}
