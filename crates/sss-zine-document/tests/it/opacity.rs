use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Opacity, ReadZineError, read_zine};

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

fn file_with_opacities(opacities: [Option<Value>; 3]) -> Vec<u8> {
    file_with_looks("opacity", opacities)
}

fn opacities_read(file: &[u8]) -> Vec<u32> {
    read_zine(file, MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.opacity().get())
        .collect()
}

// 不透明度の項目がない古いファイルは、画像、テキスト、描画のどのオブジェクトも100%として読み解ける。
#[test]
fn file_without_opacity_is_read_as_fully_opaque() {
    let file = file_with_opacities([None, None, None]);

    assert_eq!(opacities_read(&file), [100, 100, 100]);
}

// 不透明度がnullの項目も、100%として読み解ける。
#[test]
fn null_opacity_is_read_as_fully_opaque() {
    let file = file_with_opacities([Some(Value::Null), Some(json!(20)), Some(Value::Null)]);

    assert_eq!(opacities_read(&file), [100, 20, 100]);
}

// 不透明度が0から100までの整数でないファイルは、読み解けない。101、負の数、小数、文字列で確かめる。画像、テキスト、描画のどのオブジェクトの項目でも同じである。
#[test]
fn file_with_an_opacity_that_is_not_a_whole_number_from_0_to_100_is_refused() {
    for opacity in [json!(101), json!(-1), json!(50.5), json!("50")] {
        for kind in 0..3 {
            let mut opacities = [None, None, None];
            opacities[kind] = Some(opacity.clone());
            let file = file_with_opacities(opacities);

            assert_eq!(
                read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
                ReadZineError::Invalid,
                "{opacity} at {kind}"
            );
        }
    }
}
