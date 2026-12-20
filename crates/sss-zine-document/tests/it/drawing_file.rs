use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, read_zine};

use super::reading::zip_of;
use super::support::svg;

fn drawing_manifest(drawing: Value) -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [drawing]
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("drawings/1.svg", svg(20, 10).into_bytes()),
        ("drawings/bad.svg", vec![0xff, 0xfe]),
    ])
}

fn drawing_entry() -> Value {
    json!({
        "type": "drawing",
        "x": 1, "y": 2, "width": 20, "height": 10,
        "plugin": "shapes/star.wasm",
        "plugin_version": 1,
        "arguments": [{ "name": "fill", "type": "color", "value": "ffd700" }],
        "file": "drawings/1.svg"
    })
}

fn with(key: &str, value: Value) -> Value {
    let mut entry = drawing_entry();
    entry[key] = value;
    entry
}

// 描画オブジェクトの項目が合わないファイルは、開けない。プラグインの場所が空、プラグインバージョンが0、枠の幅か高さが0、引数の名前が空、引数の型が表にない、型と値が合わない、整数やseedが範囲の外、色が16進数の6桁でない、SVGのファイルがない、SVGがUTF-8でない、のどれかのときである。
#[test]
fn file_with_a_broken_drawing_is_refused() {
    let argument = |name: &str, kind: &str, value: Value| {
        with(
            "arguments",
            json!([{ "name": name, "type": kind, "value": value }]),
        )
    };
    let cases = [
        ("empty plugin", with("plugin", json!(""))),
        ("plugin version 0", with("plugin_version", json!(0))),
        ("width 0", with("width", json!(0))),
        ("height 0", with("height", json!(0))),
        ("empty name", argument("", "seed", json!(1))),
        ("unknown type", argument("a", "text", json!("x"))),
        ("type and value", argument("a", "integer", json!("5"))),
        (
            "integer out of range",
            argument("a", "integer", json!(2_147_483_648_u64)),
        ),
        ("seed out of range", argument("a", "seed", json!(-1))),
        ("short color", argument("a", "color", json!("ffd70"))),
        ("long color", argument("a", "color", json!("ffd7000"))),
        (
            "color with opacity",
            argument("a", "color", json!("ffd700ff")),
        ),
        ("color not hex", argument("a", "color", json!("ffd70z"))),
        ("missing svg", with("file", json!("drawings/2.svg"))),
        ("svg not utf-8", with("file", json!("drawings/bad.svg"))),
    ];
    assert!(read_zine(&drawing_manifest(drawing_entry()), MAX_SAVE_FILE_SIZE).is_ok());
    for (case, entry) in cases {
        assert_eq!(
            read_zine(&drawing_manifest(entry), MAX_SAVE_FILE_SIZE).unwrap_err(),
            ReadZineError::Invalid,
            "{case}"
        );
    }
}
