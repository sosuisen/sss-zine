use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, WritingMode, read_zine};

use super::reading::zip_of;

fn file_with_writing_mode(writing_mode: Option<Value>) -> Vec<u8> {
    let mut text = json!({
        "type": "text",
        "x": 10, "y": 20, "width": 100, "height": 300,
        "font_size": 32,
        "text": "sample"
    });
    if let Some(writing_mode) = writing_mode {
        text["writing_mode"] = writing_mode;
    }
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 600, "height": 400 },
        "objects": [text]
    });
    zip_of(&[("manifest.json", manifest.to_string().into_bytes())])
}

fn writing_mode_read_from(file: &[u8]) -> Result<WritingMode, ReadZineError> {
    let sheet = read_zine(file, MAX_SAVE_FILE_SIZE)?;
    Ok(sheet.objects()[0].as_text().unwrap().writing_mode())
}

// `writing_mode`のないテキストと、`null`のテキストは、横書きとして読まれる。
#[test]
fn text_without_a_writing_mode_is_read_as_horizontal() {
    assert_eq!(
        writing_mode_read_from(&file_with_writing_mode(None)),
        Ok(WritingMode::HorizontalTb)
    );
    assert_eq!(
        writing_mode_read_from(&file_with_writing_mode(Some(Value::Null))),
        Ok(WritingMode::HorizontalTb)
    );
}

// `writing_mode`が知らない値のファイルは、読み解けない。
#[test]
fn file_with_an_unknown_writing_mode_is_refused() {
    for value in [json!("vertical-lr"), json!("Vertical-rl"), json!(1)] {
        assert_eq!(
            writing_mode_read_from(&file_with_writing_mode(Some(value.clone()))),
            Err(ReadZineError::Invalid),
            "{value}"
        );
    }
}
