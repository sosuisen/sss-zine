use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Object, ReadZineError, read_zine};

use super::opacity::file_with_looks;

fn visibilities_read(file: &[u8]) -> Vec<bool> {
    read_zine(file, MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .iter()
        .map(Object::is_visible)
        .collect()
}

// `visible`を省いたときと`null`のときは、表示として読む。
#[test]
fn omitted_or_null_visibility_is_read_as_visible() {
    let file = file_with_looks("visible", [None, Some(Value::Null), Some(json!(false))]);

    assert_eq!(visibilities_read(&file), [true, true, false]);
}

// `visible`が真偽値でないファイルは、読み解けない。
#[test]
fn file_with_a_visibility_that_is_not_a_boolean_is_refused() {
    for visible in [json!(0), json!("false")] {
        let file = file_with_looks("visible", [Some(visible.clone()), None, None]);

        assert_eq!(
            read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
            ReadZineError::Invalid,
            "{visible}"
        );
    }
}
