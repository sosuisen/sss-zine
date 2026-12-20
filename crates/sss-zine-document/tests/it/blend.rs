use serde_json::{Value, json};
use sss_zine_document::{BlendMode, MAX_SAVE_FILE_SIZE, ReadZineError, read_zine};

use super::opacity::file_with_looks;

fn blends_of(objects: &[sss_zine_document::Object]) -> Vec<BlendMode> {
    objects
        .iter()
        .map(sss_zine_document::Object::blend)
        .collect()
}

// 合成方法は、通常、乗算、スクリーンの3つで、この順に並ぶ。
#[test]
fn blend_modes_are_normal_multiply_and_screen() {
    assert_eq!(
        BlendMode::ALL,
        [BlendMode::Normal, BlendMode::Multiply, BlendMode::Screen]
    );
}

fn blends_read(file: &[u8]) -> Vec<BlendMode> {
    blends_of(read_zine(file, MAX_SAVE_FILE_SIZE).unwrap().objects())
}

// 合成方法の項目がない古いファイルと、合成方法がnullの項目は、画像、テキスト、描画のどのオブジェクトも、通常として読み解ける。
#[test]
fn file_without_blend_mode_is_read_as_normal() {
    let without = file_with_looks("blend", [None, None, None]);
    let null = file_with_looks(
        "blend",
        [Some(Value::Null), Some(json!("screen")), Some(Value::Null)],
    );

    assert_eq!(blends_read(&without), [BlendMode::Normal; 3]);
    assert_eq!(
        blends_read(&null),
        [BlendMode::Normal, BlendMode::Screen, BlendMode::Normal]
    );
}

// 合成方法が"normal"、"multiply"、"screen"のどれでもないファイルは、読み解けない。知らない名前、大文字、数、空の文字列で確かめる。画像、テキスト、描画のどのオブジェクトの項目でも同じである。
#[test]
fn file_with_an_unknown_blend_mode_is_refused() {
    for blend in [json!("overlay"), json!("Multiply"), json!(1), json!("")] {
        for kind in 0..3 {
            let mut blends = [None, None, None];
            blends[kind] = Some(blend.clone());
            let file = file_with_looks("blend", blends);

            assert_eq!(
                read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
                ReadZineError::Invalid,
                "{blend} at {kind}"
            );
        }
    }
}
