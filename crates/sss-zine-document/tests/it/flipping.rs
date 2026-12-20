use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, Object, ReadZineError, read_zine};

use super::opacity::file_with_looks;

fn flips_of(objects: &[Object]) -> Vec<(bool, bool)> {
    objects
        .iter()
        .map(|object| {
            (
                object.is_flipped_horizontally(),
                object.is_flipped_vertically(),
            )
        })
        .collect()
}

fn flips_read(file: &[u8]) -> Vec<(bool, bool)> {
    flips_of(read_zine(file, MAX_SAVE_FILE_SIZE).unwrap().objects())
}

// 反転の項目がない古いファイルと、反転がnullの項目は、反転していないものとして読み解ける。
#[test]
fn file_without_flip_or_with_null_is_read_as_not_flipped() {
    for key in ["flip_horizontal", "flip_vertical"] {
        let without = file_with_looks(key, [None, None, None]);
        let null = file_with_looks(key, [Some(Value::Null), Some(json!(true)), None]);

        assert_eq!(flips_read(&without), [(false, false); 3], "{key}");
        let read: Vec<bool> = flips_read(&null)
            .into_iter()
            .map(|(horizontal, vertical)| horizontal || vertical)
            .collect();
        assert_eq!(read, [false, true, false], "{key}");
    }
}

// 反転が真偽値でないファイルは、読み解けない。画像、テキスト、描画のどのオブジェクトの項目でも同じである。
#[test]
fn file_with_a_flip_that_is_not_a_bool_is_refused() {
    for key in ["flip_horizontal", "flip_vertical"] {
        for value in [json!(1), json!("true")] {
            for kind in 0..3 {
                let mut values = [None, None, None];
                values[kind] = Some(value.clone());
                let file = file_with_looks(key, values);

                assert_eq!(
                    read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
                    ReadZineError::Invalid,
                    "{key} {value} at {kind}"
                );
            }
        }
    }
}
