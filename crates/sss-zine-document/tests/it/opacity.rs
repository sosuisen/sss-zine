use serde_json::{Value, json};
use sss_zine_document::Opacity;

use super::reading::{rgba_png, zip_of};
use super::support::svg;

// 不透明度は、入力欄の文字列から作られる。0と100も、不透明度になる。全角の数字も読む。
#[test]
fn opacity_is_parsed_from_the_text_of_the_field() {
    for (text, opacity) in [("50", 50), ("0", 0), ("100", 100), ("４０", 40)] {
        assert_eq!(Opacity::parse(text).unwrap().get(), opacity, "{text:?}");
    }
}

// 0から100までの整数でない文字列は、不透明度にならない。
#[test]
fn text_that_is_not_a_whole_number_from_0_to_100_is_not_an_opacity() {
    for text in [
        "",
        " ",
        "101",
        "-1",
        "1.5",
        "50%",
        " 5",
        "5 ",
        "abc",
        "4294967296",
    ] {
        assert!(Opacity::parse(text).is_err(), "{text:?}");
    }
}

pub(super) fn file_with_looks(key: &str, values: [Option<Value>; 3]) -> Vec<u8> {
    let mut objects = [
        json!({
            "type": "image",
            "x": 40, "y": 60, "width": 4, "height": 3,
            "file": "images/1.png",
            "name": "sample.png"
        }),
        json!({
            "type": "text",
            "x": 0, "y": 0, "width": 400, "height": 120,
            "font_size": 32,
            "text": "sample"
        }),
        json!({
            "type": "drawing",
            "x": 1, "y": 2, "width": 20, "height": 10,
            "plugin": "shapes/star.wasm",
            "plugin_version": 1,
            "arguments": [],
            "file": "drawings/1.svg"
        }),
    ];
    for (object, value) in objects.iter_mut().zip(values) {
        if let Some(value) = value {
            object[key] = value;
        }
    }
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": objects
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/1.png", rgba_png(4, 3)),
        ("drawings/1.svg", svg(20, 10).into_bytes()),
    ])
}
