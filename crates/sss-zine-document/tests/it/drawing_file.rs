use serde_json::{Value, json};
use sss_zine_document::{
    DrawingObject, Frame, MAX_SAVE_FILE_SIZE, ObjectId, ReadZineError, read_zine,
};

use super::support::{drawing_entry, drawing_entry_with, drawing_manifest, svg};

// 描画オブジェクトの項目が合わないファイルは、開けない。プラグインのファイル名が空、`plugin`が`/`で終わりファイル名がない、プラグインバージョンが0、枠の幅か高さが0、引数の名前が空、引数の型が表にない、型と値が合わない、整数やseedが範囲の外、色が16進数の6桁でない、SVGのファイルがない、SVGがUTF-8でない、のどれかのときである。
#[test]
fn file_with_a_broken_drawing_is_refused() {
    let argument = |name: &str, kind: &str, value: Value| {
        drawing_entry_with(
            "arguments",
            json!([{ "name": name, "type": kind, "value": value }]),
        )
    };
    let cases = [
        ("empty plugin", drawing_entry_with("plugin", json!(""))),
        (
            "plugin without a file name",
            drawing_entry_with("plugin", json!("shapes/")),
        ),
        (
            "plugin version 0",
            drawing_entry_with("plugin_version", json!(0)),
        ),
        ("width 0", drawing_entry_with("width", json!(0))),
        ("height 0", drawing_entry_with("height", json!(0))),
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
        (
            "missing svg",
            drawing_entry_with("file", json!("drawings/2.svg")),
        ),
        (
            "svg not utf-8",
            drawing_entry_with("file", json!("drawings/bad.svg")),
        ),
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

// プラグインの場所にフォルダーのパスがあるファイルを読むと、描画オブジェクトは、ファイル名だけを持つ。今までのファイルには、フォルダーのパスも書かれている。
#[test]
fn folders_of_the_plugin_in_a_file_are_dropped() {
    let file = drawing_manifest(drawing_entry_with("plugin", json!("shapes/new/star.wasm")));

    let sheet = read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap();

    let drawing = sheet.objects()[0].as_drawing().unwrap();
    assert_eq!(drawing.plugin(), "star.wasm");
}

// フォルダーのパスがあるプラグインの場所から作った描画オブジェクトは、ファイル名だけを持つ。
#[test]
fn new_drawing_keeps_only_the_file_name_of_the_plugin() {
    let drawing = DrawingObject::new(
        ObjectId::new(1),
        "shapes/new/star.wasm".to_owned(),
        1,
        Vec::new(),
        svg(20, 10),
        Frame::whole(0, 0, 20, 10),
    );

    assert_eq!(drawing.plugin(), "star.wasm");
}

// 描画オブジェクトのプラグインのファイル名は、変えられる。フォルダーのパスがあるときは、ファイル名だけを持つ。
#[test]
fn plugin_of_a_drawing_can_be_set_and_keeps_only_the_file_name() {
    let mut drawing = DrawingObject::new(
        ObjectId::new(1),
        "star.wasm".to_owned(),
        1,
        Vec::new(),
        svg(20, 10),
        Frame::whole(0, 0, 20, 10),
    );

    drawing.set_plugin("shapes/example.star.wasm");

    assert_eq!(drawing.plugin(), "example.star.wasm");
}
